#![allow(unsafe_code)]

use super::programlet_symbols::ProgramletWordSource;
use super::*;

pub const WORKING_STORAGE_BINDING_WORDS: usize = 5;
pub const MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS: usize = 8;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkingStorageBinding {
    pub name_offset: u32,
    pub name_length: u32,
    pub value_kind: u32,
    pub length: u32,
    pub payload_offset: u32,
}

impl WorkingStorageBinding {
    pub const EMPTY: Self = Self {
        name_offset: 0,
        name_length: 0,
        value_kind: 0,
        length: 0,
        payload_offset: 0,
    };
}

pub struct WorkingStorageView<'a> {
    bindings: &'a [WorkingStorageBinding],
    names: &'a [u32],
    payload: WorkingPayload<'a>,
}

enum WorkingPayload<'a> {
    Exclusive(&'a mut [u32]),
    Parallel { pointer: *mut u32, length: usize },
}

impl<'a> WorkingStorageView<'a> {
    pub const fn new(
        bindings: &'a [WorkingStorageBinding],
        names: &'a [u32],
        payload: &'a mut [u32],
    ) -> Self {
        Self {
            bindings,
            names,
            payload: WorkingPayload::Exclusive(payload),
        }
    }

    /// Build a view for one worker in a disjoint-lane execution.
    ///
    /// # Safety
    /// Every concurrently constructed view over this payload must write only
    /// disjoint lanes, and no caller may request `payload_words` while workers
    /// are active. The caller must keep the allocation and metadata alive for
    /// `'a` and must not access the payload until all workers finish.
    pub unsafe fn new_parallel(
        bindings: &'a [WorkingStorageBinding],
        names: &'a [u32],
        payload: *mut u32,
        payload_words: usize,
    ) -> Self {
        Self {
            bindings,
            names,
            payload: WorkingPayload::Parallel {
                pointer: payload,
                length: payload_words,
            },
        }
    }

    pub fn bindings(&self) -> &[WorkingStorageBinding] {
        self.bindings
    }

    pub fn name_word(&self, index: usize) -> Option<u32> {
        self.names.get(index).copied()
    }

    pub fn read_float32(&self, binding: usize, lane: usize) -> Option<u32> {
        let descriptor = *self.bindings.get(binding)?;
        if descriptor.value_kind != VALUE_VECTOR_FLOAT32 || lane >= descriptor.length as usize {
            return None;
        }
        let offset = (descriptor.payload_offset as usize).checked_add(lane)?;
        match &self.payload {
            WorkingPayload::Exclusive(payload) => payload.get(offset).copied(),
            WorkingPayload::Parallel { pointer, length } => {
                if offset >= *length || pointer.is_null() {
                    return None;
                }
                // SAFETY: the constructor's contract keeps the payload live;
                // this read is in bounds and loop-parallel candidates do not
                // read lanes another worker writes.
                Some(unsafe { *pointer.add(offset) })
            }
        }
    }

    pub fn write_float32(&mut self, binding: usize, lane: usize, bits: u32) -> Result<(), u32> {
        let descriptor = *self.bindings.get(binding).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        if descriptor.value_kind != VALUE_VECTOR_FLOAT32 || lane >= descriptor.length as usize {
            return Err(ERROR_VECTOR_WIDTH);
        }
        let offset = (descriptor.payload_offset as usize)
            .checked_add(lane)
            .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        match &mut self.payload {
            WorkingPayload::Exclusive(payload) => {
                let target = payload.get_mut(offset).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                *target = bits;
            }
            WorkingPayload::Parallel { pointer, length } => {
                if offset >= *length || pointer.is_null() {
                    return Err(ERROR_MALFORMED_VECTOR);
                }
                // SAFETY: the constructor's caller proves every concurrent
                // writer targets a distinct lane and retains the allocation.
                unsafe { *pointer.add(offset) = bits };
            }
        }
        Ok(())
    }

    pub fn payload_words(&self) -> &[u32] {
        match &self.payload {
            WorkingPayload::Exclusive(payload) => payload,
            WorkingPayload::Parallel { pointer, length } => {
                if *length == 0 || pointer.is_null() {
                    return &[];
                }
                // SAFETY: callers of `new_parallel` promise not to request a
                // whole-buffer view while workers may be writing.
                unsafe { core::slice::from_raw_parts(*pointer, *length) }
            }
        }
    }
}

impl ProgramletWordSource for WorkingStorageView<'_> {
    fn word_count(&self) -> usize {
        self.names.len()
    }

    fn word_at(&self, index: usize) -> Option<u32> {
        self.names.get(index).copied()
    }
}

/// Discover wide mutable float vectors declared in a programlet. The returned
/// bindings are ordered by declaration and use stable names from the program;
/// payload offsets are word offsets in a caller-owned working buffer.
pub fn discover_programlet_working_storage(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    bindings: &mut [WorkingStorageBinding],
    names: &mut [u32],
) -> Result<(usize, usize, usize), u32> {
    let mut binding_count = 0usize;
    let mut name_count = 0usize;
    let mut payload_words = 0usize;
    let mut codelet = 0usize;
    while codelet < codelet_count {
        let (token_count, next_codelet) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            codelet,
        )?;
        let view = SentenceView::new(words, base_codelet + codelet, token_count);
        let mut sentence = ParsedSentence::empty();
        let parse_error = parse_sentence(&view, &mut sentence);
        if parse_error == 0 && is_programlet_vector_declaration(&sentence, &view) {
            let (name, length) =
                mutable_vector_declaration(words, base_codelet + codelet, next_codelet - codelet)?;
            if length > MAX_VECTOR_LANES {
                if binding_count >= bindings.len() {
                    return Err(ERROR_FRAME_CAPACITY);
                }
                let Some(next_names) = name_count.checked_add(name.length) else {
                    return Err(ERROR_FRAME_CAPACITY);
                };
                let Some(next_payload) = payload_words.checked_add(length) else {
                    return Err(ERROR_FRAME_CAPACITY);
                };
                if next_names > names.len()
                    || payload_words > u32::MAX as usize
                    || length > u32::MAX as usize
                {
                    return Err(ERROR_FRAME_CAPACITY);
                }
                let mut offset = 0usize;
                while offset < name.length {
                    let token_offset = name.start + offset;
                    let token_codelet = base_codelet + codelet + token_offset / (CODELET_WORDS - 1);
                    let token_slot = token_offset % (CODELET_WORDS - 1) + 1;
                    let value = word(words, token_codelet, token_slot);
                    if value > MAX_U16 {
                        return Err(ERROR_MALFORMED_VECTOR);
                    }
                    names[name_count + offset] = value;
                    offset += 1;
                }
                let mut previous = 0usize;
                while previous < binding_count {
                    let descriptor = bindings[previous];
                    if descriptor.name_length as usize == name.length {
                        let mut same = true;
                        let mut index = 0usize;
                        while index < name.length {
                            if names[descriptor.name_offset as usize + index]
                                != names[name_count + index]
                            {
                                same = false;
                                break;
                            }
                            index += 1;
                        }
                        if same {
                            return Err(ERROR_DUPLICATE_SIGNATURE);
                        }
                    }
                    previous += 1;
                }
                bindings[binding_count] = WorkingStorageBinding {
                    name_offset: name_count as u32,
                    name_length: name.length as u32,
                    value_kind: VALUE_VECTOR_FLOAT32,
                    length: length as u32,
                    payload_offset: payload_words as u32,
                };
                binding_count += 1;
                name_count = next_names;
                payload_words = next_payload;
            }
        }
        codelet = next_codelet;
    }
    Ok((binding_count, name_count, payload_words))
}
