use super::numeric::quote_header;
use super::programlet_frame::{
    VECTOR_SOURCE_LOCAL, VECTOR_SOURCE_QUOTE, VECTOR_SOURCE_STORAGE, VECTOR_SOURCE_WORKING_STORAGE,
};
use super::programlet_symbols::ProgramletWordSource;
use super::programlet_vector_storage::{read_vector_words, write_vector_words};
use super::*;
#[path = "programlet_vector_values/quote.rs"]
mod quote;
use quote::{select_quote_element, vector_from_quote};

#[path = "programlet_vector_values/floats.rs"]
mod floats;
pub(super) use floats::{read_programlet_float, write_programlet_scalar};

fn read_local_vector_values(
    backing: &[u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    frame: usize,
    slot: usize,
) -> [u32; RESULT_WORDS] {
    if frame >= MAX_PROGRAMLET_CALL_DEPTH || slot >= MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS {
        return [0; RESULT_WORDS];
    }
    let base = (frame * MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS + slot) * RESULT_WORDS;
    read_vector_words(backing, base)
}

pub(super) fn write_local_vector_values(
    backing: &mut [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    frame: usize,
    slot: usize,
    values: &[u32; RESULT_WORDS],
) {
    if frame >= MAX_PROGRAMLET_CALL_DEPTH || slot >= MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS {
        return;
    }
    let base = (frame * MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS + slot) * RESULT_WORDS;
    write_vector_words(backing, base, values);
}

#[derive(Clone, Copy)]
pub(super) struct ProgramletVectorValue {
    pub kind: u32,
    pub length: usize,
    pub values: [u32; RESULT_WORDS],
}

impl ProgramletVectorValue {
    const EMPTY: Self = Self {
        kind: 0,
        length: 0,
        values: [0; RESULT_WORDS],
    };
}

pub(super) fn find_programlet_vector_slot(
    source: &impl ProgramletWordSource,
    name: NameSpan,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
) -> Option<usize> {
    let mut index = 0;
    while index < slots.len() {
        let slot = array_at!(*slots, index);
        if slot.value_kind != 0
            && names_equal(
                source,
                name,
                symbols,
                NameSpan {
                    start: slot.name_offset as usize,
                    length: slot.name_length as usize,
                },
            )
        {
            return Some(index);
        }
        index += 1;
    }
    None
}

pub(super) fn find_working_storage_binding(
    source: &impl ProgramletWordSource,
    name: NameSpan,
    working_storage: &WorkingStorageView<'_>,
) -> Option<usize> {
    let bindings = working_storage.bindings();
    let mut index = 0;
    while index < bindings.len() {
        let binding = array_at!(*bindings, index);
        if binding.name_length as usize == name.length
            && names_equal(
                source,
                name,
                working_storage,
                NameSpan {
                    start: binding.name_offset as usize,
                    length: binding.name_length as usize,
                },
            )
        {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn name_from_field(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
) -> Result<NameSpan, u32> {
    let mut name = NameSpan::EMPTY;
    let mut kind = 0;
    let error = typed_name_span(tokens, field, &mut name, &mut kind);
    if error != 0 {
        return Err(error);
    }
    Ok(name)
}

fn vector_quote_shape(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
) -> Result<(u32, usize), u32> {
    if field.length == 0 {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let header_word = sentence_at!(*tokens, field.start);
    let header = quote_header(header_word);
    if header.valid == 0 || !matches!((header.sort, header.scalar_bytes), (4, 2) | (6, 4) | (6, 8))
    {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    if header_word & 0x0700 == 0 {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let words_per_lane = header.scalar_bytes as usize / 2;
    let mut cursor = field.start + 1;
    let end = field.start + field.length;
    let length = if header.explicit != 0 {
        if cursor >= end {
            return Err(ERROR_MALFORMED_VECTOR);
        }
        let length = sentence_at!(*tokens, cursor) as usize;
        cursor += 1;
        length
    } else {
        header
            .fixed_length
            .checked_div(words_per_lane as u32)
            .ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize
    };
    let payload_words = length.checked_mul(words_per_lane).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let kind = match (header.sort, header.scalar_bytes) {
        (4, 2) => VALUE_VECTOR_U16,
        (6, 4) => VALUE_VECTOR_FLOAT32,
        (6, 8) => VALUE_VECTOR_FLOAT64,
        _ => return Err(ERROR_UNSUPPORTED_VECTOR),
    };
    if length == 0 || length > MAX_U16 as usize || cursor.checked_add(payload_words) != Some(end) {
        return Err(ERROR_VECTOR_WIDTH);
    }
    #[cfg(not(feature = "shader-f64"))]
    if header.scalar_bytes == 8 {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    // Validate the whole counted quote once when the invocation captures it.
    // Later lane selections can then access one element without rescanning the array.
    let mut lane = 0;
    while lane < length {
        let lane_start = cursor + lane * words_per_lane;
        if kind == VALUE_VECTOR_FLOAT32 {
            let low =
                sentence_at!(*tokens, lane_start) | (sentence_at!(*tokens, lane_start + 1) << 16);
            if low & 0x7f80_0000 == 0x7f80_0000 {
                return Err(ERROR_FLOAT_DOMAIN);
            }
        } else if kind == VALUE_VECTOR_FLOAT64 {
            #[cfg(feature = "shader-f64")]
            {
                let high = sentence_at!(*tokens, lane_start + 2)
                    | (sentence_at!(*tokens, lane_start + 3) << 16);
                if high & 0x7ff0_0000 == 0x7ff0_0000 {
                    return Err(ERROR_FLOAT_DOMAIN);
                }
            }
        }
        lane += 1;
    }
    Ok((kind, length))
}

pub(super) fn programlet_vector_argument_reference(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    frame_index: usize,
    slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    _working_storage: &WorkingStorageView<'_>,
    storage: &StorageView<'_>,
) -> Result<ProgramletArgument, u32> {
    if field.length > 0 && quote_header(sentence_at!(*tokens, field.start)).valid != 0 {
        let (kind, length) = vector_quote_shape(tokens, field)?;
        return Ok(ProgramletArgument {
            role: field.role,
            value_kind: kind,
            vector_length: length as u32,
            vector_source_kind: VECTOR_SOURCE_QUOTE,
            vector_source_index: tokens.word_index(field.start) as u32,
            vector_source_length: field.length as u32,
            ..ProgramletArgument::EMPTY
        });
    }

    let name = name_from_field(tokens, field)?;
    if let Some(index) = find_argument(tokens, name, symbols, arguments) {
        let mut argument = array_at!(*arguments, index);
        if !matches!(
            argument.value_kind,
            VALUE_VECTOR_U16 | VALUE_VECTOR_FLOAT32 | VALUE_VECTOR_FLOAT64
        ) || argument.vector_source_kind == 0
        {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        argument.role = field.role;
        argument.name_offset = 0;
        argument.name_length = 0;
        return Ok(argument);
    }

    let Some(index) = find_programlet_vector_slot(tokens, name, symbols, slots) else {
        return storage_vector_argument_reference(tokens, name, field.role, storage)?
            .ok_or(ERROR_MALFORMED_VECTOR);
    };
    let slot = array_at!(*slots, index);
    if slot.storage_binding != 0 {
        return Ok(ProgramletArgument {
            role: field.role,
            value_kind: slot.value_kind,
            vector_length: slot.length,
            vector_source_kind: VECTOR_SOURCE_WORKING_STORAGE,
            vector_source_index: slot.storage_binding - 1,
            ..ProgramletArgument::EMPTY
        });
    }
    Ok(ProgramletArgument {
        role: field.role,
        value_kind: slot.value_kind,
        vector_length: slot.length,
        vector_source_kind: VECTOR_SOURCE_LOCAL,
        vector_source_index: index as u32,
        vector_source_frame: frame_index as u32,
        ..ProgramletArgument::EMPTY
    })
}

fn storage_vector_argument_reference(
    tokens: &SentenceView<'_, impl VliwWord>,
    name: NameSpan,
    role: u32,
    storage: &StorageView<'_>,
) -> Result<Option<ProgramletArgument>, u32> {
    let mut found = None;
    let mut section = 0;
    while section < storage.section_count() {
        let name_offset = storage.descriptor(section, 0).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
        let name_length = storage.descriptor(section, 1).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
        if name.length == name_length {
            let mut same = true;
            let mut index = 0;
            while index < name_length {
                same &= sentence_at!(*tokens, name.start + index)
                    == storage
                        .name_word(name_offset + index)
                        .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                index += 1;
            }
            if same {
                if found.is_some() {
                    return Err(ERROR_DUPLICATE_SIGNATURE);
                }
                let payload_offset = storage.descriptor(section, 2).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                let byte_length = storage.descriptor(section, 3).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
                let element_width = storage.descriptor(section, 4).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                let element_count = storage.descriptor(section, 5).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
                let element_type = storage.descriptor(section, 6).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                let rank = storage.descriptor(section, 7).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                if !matches!(element_type, FLOAT_CLASS) || !matches!(element_width, 4 | 8) {
                    return Err(ERROR_UNSUPPORTED_VECTOR);
                }
                if element_count == 0
                    || element_count.checked_mul(element_width as usize) != Some(byte_length)
                    || (payload_offset as usize).checked_add(byte_length).is_none()
                {
                    return Err(ERROR_MALFORMED_VECTOR);
                }
                let (length, rows) = match rank {
                    1 => {
                        let elements = storage.shape(section, 0).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
                        if elements != element_count {
                            return Err(ERROR_MALFORMED_VECTOR);
                        }
                        (elements, 0)
                    }
                    2 => {
                        let rows = storage.shape(section, 0).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
                        let columns = storage.shape(section, 1).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
                        if rows.checked_mul(columns) != Some(element_count) {
                            return Err(ERROR_MALFORMED_VECTOR);
                        }
                        (columns, rows)
                    }
                    _ => return Err(ERROR_UNSUPPORTED_VECTOR),
                };
                let length = u32::try_from(length).map_err(|_| ERROR_VECTOR_WIDTH)?;
                let rows = u32::try_from(rows).map_err(|_| ERROR_VECTOR_WIDTH)?;
                found = Some(ProgramletArgument {
                    role,
                    value_kind: if element_width == 4 {
                        VALUE_VECTOR_FLOAT32
                    } else {
                        VALUE_VECTOR_FLOAT64
                    },
                    vector_length: length,
                    vector_source_kind: VECTOR_SOURCE_STORAGE,
                    vector_source_index: section as u32,
                    vector_source_frame: rank,
                    vector_source_length: rows,
                    ..ProgramletArgument::EMPTY
                });
            }
        }
        section += 1;
    }
    Ok(found)
}

pub(super) fn programlet_field_is_vector(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
) -> bool {
    if field.length == 0 {
        return false;
    }
    let header = quote_header(sentence_at!(*tokens, field.start));
    if header.valid != 0 {
        return matches!((header.sort, header.scalar_bytes), (4, 2) | (6, 4) | (6, 8))
            && (sentence_at!(*tokens, field.start) & 0x0700) != 0;
    }
    let Ok(name) = name_from_field(tokens, field) else {
        return false;
    };
    if let Some(index) = find_argument(tokens, name, symbols, arguments) {
        if matches!(
            array_at!(*arguments, index).value_kind,
            VALUE_VECTOR_U16 | VALUE_VECTOR_FLOAT32 | VALUE_VECTOR_FLOAT64
        ) {
            return true;
        }
    }
    find_programlet_vector_slot(tokens, name, symbols, slots).is_some()
}

fn find_argument(
    source: &impl ProgramletWordSource,
    name: NameSpan,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
) -> Option<usize> {
    let mut index = 0;
    while index < arguments.len() {
        let argument = array_at!(*arguments, index);
        if argument.name_length != 0
            && names_equal(
                source,
                name,
                symbols,
                NameSpan {
                    start: argument.name_offset as usize,
                    length: argument.name_length as usize,
                },
            )
        {
            return Some(index);
        }
        index += 1;
    }
    None
}

pub(super) fn read_programlet_vector(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    frame_index: usize,
    slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &[u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &WorkingStorageView<'_>,
    storage: &StorageView<'_>,
) -> Result<ProgramletVectorValue, u32> {
    if field.length > 0 {
        let header = quote_header(sentence_at!(*tokens, field.start));
        if header.valid != 0 {
            return vector_from_quote(tokens, tokens.word_index(field.start), field.length);
        }
    }
    let name = name_from_field(tokens, field)?;
    if let Some(index) = find_argument(tokens, name, symbols, arguments) {
        let argument = array_at!(*arguments, index);
        if !matches!(
            argument.value_kind,
            VALUE_VECTOR_U16 | VALUE_VECTOR_FLOAT32 | VALUE_VECTOR_FLOAT64
        ) || argument.vector_length == 0
            || argument.vector_length as usize
                > if argument.value_kind == VALUE_VECTOR_U16 {
                    RESULT_WORDS
                } else {
                    MAX_VECTOR_LANES
                }
        {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        return match argument.vector_source_kind {
            VECTOR_SOURCE_QUOTE => {
                let source_start = argument.vector_source_index as usize;
                let source_length = argument.vector_source_length as usize;
                if !tokens.word_span_is_valid(source_start, source_length) {
                    return Err(ERROR_MALFORMED_VECTOR);
                }
                vector_from_quote(tokens, source_start, source_length)
            }
            VECTOR_SOURCE_LOCAL => Ok(ProgramletVectorValue {
                kind: argument.value_kind,
                length: argument.vector_length as usize,
                values: read_local_vector_values(
                    vector_values,
                    argument.vector_source_frame as usize,
                    argument.vector_source_index as usize,
                ),
            }),
            VECTOR_SOURCE_WORKING_STORAGE => {
                if argument.value_kind != VALUE_VECTOR_FLOAT32
                    || argument.vector_length as usize > MAX_VECTOR_LANES
                {
                    return Err(ERROR_UNSUPPORTED_VECTOR);
                }
                let mut values = [0; RESULT_WORDS];
                let mut lane = 0;
                while lane < argument.vector_length as usize {
                    array_put!(
                        &mut values,
                        lane,
                        working_storage
                            .read_float32(argument.vector_source_index as usize, lane)
                            .ok_or(ERROR_MALFORMED_UNAVAILABLE)?
                    );
                    lane += 1;
                }
                Ok(ProgramletVectorValue {
                    kind: argument.value_kind,
                    length: argument.vector_length as usize,
                    values,
                })
            }
            VECTOR_SOURCE_STORAGE => {
                if argument.vector_source_frame != 1
                    || argument.vector_length as usize > MAX_VECTOR_LANES
                {
                    return Err(ERROR_UNSUPPORTED_VECTOR);
                }
                let mut values = [0; RESULT_WORDS];
                let mut lane = 0;
                while lane < argument.vector_length as usize {
                    let value = select_programlet_vector_argument_element(
                        tokens,
                        argument,
                        vector_values,
                        working_storage,
                        storage,
                        None,
                        lane,
                    )?;
                    array_put!(&mut values, lane, value.bits);
                    lane += 1;
                }
                Ok(ProgramletVectorValue {
                    kind: argument.value_kind,
                    length: argument.vector_length as usize,
                    values,
                })
            }
            _ => Err(ERROR_UNSUPPORTED_VECTOR),
        };
    }
    let Some(index) = find_programlet_vector_slot(tokens, name, symbols, slots) else {
        return Err(ERROR_MALFORMED_VECTOR);
    };
    let slot = array_at!(*slots, index);
    if slot.storage_binding != 0 {
        if slot.value_kind != VALUE_VECTOR_FLOAT32 || slot.length as usize > MAX_VECTOR_LANES {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        let mut values = [0; RESULT_WORDS];
        let mut lane = 0;
        while lane < slot.length as usize {
            array_put!(
                &mut values,
                lane,
                working_storage
                    .read_float32(slot.storage_binding as usize - 1, lane)
                    .ok_or(ERROR_MALFORMED_UNAVAILABLE)?
            );
            lane += 1;
        }
        return Ok(ProgramletVectorValue {
            kind: slot.value_kind,
            length: slot.length as usize,
            values,
        });
    }
    Ok(ProgramletVectorValue {
        kind: slot.value_kind,
        length: slot.length as usize,
        values: read_local_vector_values(vector_values, frame_index, index),
    })
}

pub(super) fn select_programlet_vector_element(
    tokens: &SentenceView<'_, impl VliwWord>,
    field: SentenceField,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    frame_index: usize,
    slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &[u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &WorkingStorageView<'_>,
    storage: &StorageView<'_>,
    lane: usize,
) -> Result<ProgramletNumber, u32> {
    if field.length > 0 && quote_header(sentence_at!(*tokens, field.start)).valid != 0 {
        let (_, length) = vector_quote_shape(tokens, field)?;
        if length > MAX_VECTOR_LANES {
            return select_quote_element(
                tokens,
                tokens.word_index(field.start),
                field.length,
                lane,
            );
        }
    } else {
        let name = name_from_field(tokens, field)?;
        if let Some(index) = find_argument(tokens, name, symbols, arguments) {
            let argument = array_at!(*arguments, index);
            if matches!(
                argument.vector_source_kind,
                VECTOR_SOURCE_QUOTE | VECTOR_SOURCE_WORKING_STORAGE
            ) && argument.vector_length as usize > MAX_VECTOR_LANES
            {
                if argument.vector_source_kind == VECTOR_SOURCE_WORKING_STORAGE {
                    return select_programlet_vector_argument_element(
                        tokens,
                        argument,
                        vector_values,
                        working_storage,
                        storage,
                        None,
                        lane,
                    );
                }
                let source_start = argument.vector_source_index as usize;
                let source_length = argument.vector_source_length as usize;
                if !tokens.word_span_is_valid(source_start, source_length) {
                    return Err(ERROR_MALFORMED_VECTOR);
                }
                return select_quote_element(tokens, source_start, source_length, lane);
            }
        }
    }

    let vector = read_programlet_vector(
        tokens,
        field,
        symbols,
        arguments,
        frame_index,
        slots,
        vector_values,
        working_storage,
        storage,
    )?;
    if lane >= vector.length {
        return Err(ERROR_VECTOR_WIDTH);
    }
    if vector.kind == VALUE_VECTOR_U16 {
        return Ok(ProgramletNumber {
            bits: array_at!(vector.values, lane),
            high: 0,
            kind: VALUE_UNSIGNED,
        });
    }
    if vector.kind == VALUE_VECTOR_FLOAT32 {
        return Ok(ProgramletNumber {
            bits: array_at!(vector.values, lane),
            high: 0,
            kind: VALUE_FLOAT32,
        });
    }
    if vector.kind != VALUE_VECTOR_FLOAT64 {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    #[cfg(not(feature = "shader-f64"))]
    return Err(ERROR_UNSUPPORTED_VECTOR);
    #[cfg(feature = "shader-f64")]
    Ok(ProgramletNumber {
        bits: array_at!(vector.values, lane * 2),
        high: array_at!(vector.values, lane * 2 + 1),
        kind: VALUE_FLOAT64,
    })
}

pub(super) fn select_programlet_vector_argument_element(
    tokens: &SentenceView<'_, impl VliwWord>,
    argument: ProgramletArgument,
    vector_values: &[u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &WorkingStorageView<'_>,
    storage: &StorageView<'_>,
    row_index: Option<usize>,
    lane: usize,
) -> Result<ProgramletNumber, u32> {
    if lane >= argument.vector_length as usize {
        return Err(ERROR_VECTOR_WIDTH);
    }
    match argument.vector_source_kind {
        VECTOR_SOURCE_QUOTE => {
            let source_start = argument.vector_source_index as usize;
            let source_length = argument.vector_source_length as usize;
            if !tokens.word_span_is_valid(source_start, source_length) {
                return Err(ERROR_MALFORMED_VECTOR);
            }
            select_quote_element(tokens, source_start, source_length, lane)
        }
        VECTOR_SOURCE_LOCAL => {
            let values = read_local_vector_values(
                vector_values,
                argument.vector_source_frame as usize,
                argument.vector_source_index as usize,
            );
            match argument.value_kind {
                VALUE_VECTOR_U16 => Ok(ProgramletNumber {
                    bits: array_at!(values, lane),
                    high: 0,
                    kind: VALUE_UNSIGNED,
                }),
                VALUE_VECTOR_FLOAT32 => Ok(ProgramletNumber {
                    bits: array_at!(values, lane),
                    high: 0,
                    kind: VALUE_FLOAT32,
                }),
                VALUE_VECTOR_FLOAT64 => {
                    #[cfg(not(feature = "shader-f64"))]
                    return Err(ERROR_UNSUPPORTED_VECTOR);
                    #[cfg(feature = "shader-f64")]
                    Ok(ProgramletNumber {
                        bits: array_at!(values, lane * 2),
                        high: array_at!(values, lane * 2 + 1),
                        kind: VALUE_FLOAT64,
                    })
                }
                _ => Err(ERROR_UNSUPPORTED_VECTOR),
            }
        }
        VECTOR_SOURCE_WORKING_STORAGE if argument.value_kind == VALUE_VECTOR_FLOAT32 => {
            Ok(ProgramletNumber {
                bits: working_storage
                    .read_float32(argument.vector_source_index as usize, lane)
                    .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
                high: 0,
                kind: VALUE_FLOAT32,
            })
        }
        VECTOR_SOURCE_STORAGE => {
            let section = argument.vector_source_index as usize;
            let descriptor_payload_offset =
                storage.descriptor(section, 2).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
            let element_width = storage.descriptor(section, 4).ok_or(ERROR_MALFORMED_UNAVAILABLE)? as usize;
            let rank = storage.descriptor(section, 7).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
            let row_offset = match rank {
                1 if row_index.is_none() => 0,
                2 => {
                    let row = row_index.ok_or(ERROR_UNSUPPORTED_UNAVAILABLE)?;
                    if row >= argument.vector_source_length as usize {
                        return Err(ERROR_VECTOR_WIDTH);
                    }
                    row.checked_mul(argument.vector_length as usize)
                        .and_then(|index| index.checked_mul(element_width))
                        .ok_or(ERROR_MALFORMED_UNAVAILABLE)?
                }
                _ => return Err(ERROR_UNSUPPORTED_VECTOR),
            };
            let byte_offset = descriptor_payload_offset
                .checked_add(row_offset)
                .and_then(|offset| offset.checked_add(lane.checked_mul(element_width)?))
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
            match argument.value_kind {
                VALUE_VECTOR_FLOAT32 if element_width == 4 => Ok(ProgramletNumber {
                    bits: storage
                        .read_payload_u32(byte_offset)
                        .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
                    high: 0,
                    kind: VALUE_FLOAT32,
                }),
                VALUE_VECTOR_FLOAT64 if element_width == 8 => {
                    #[cfg(not(feature = "shader-f64"))]
                    return Err(ERROR_UNSUPPORTED_VECTOR);
                    #[cfg(feature = "shader-f64")]
                    {
                        let bits = storage
                            .read_payload_u64(byte_offset)
                            .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                        Ok(ProgramletNumber {
                            bits: bits as u32,
                            high: (bits >> 32) as u32,
                            kind: VALUE_FLOAT64,
                        })
                    }
                }
                _ => Err(ERROR_UNSUPPORTED_VECTOR),
            }
        }
        _ => Err(ERROR_UNSUPPORTED_VECTOR),
    }
}

pub(super) fn write_programlet_vector(
    tokens: &SentenceView<'_, impl VliwWord>,
    output: SentenceField,
    symbols: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    symbol_used: &mut usize,
    result: ProgramletVectorValue,
    slots: &mut [ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &mut [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    frame_index: usize,
) -> Result<(), u32> {
    let mut name = NameSpan::EMPTY;
    let mut expected_kind = 0;
    let error = typed_name_span(tokens, output, &mut name, &mut expected_kind);
    if error != 0 {
        return Err(error);
    }
    let max_length = if result.kind == VALUE_VECTOR_U16 {
        RESULT_WORDS
    } else {
        MAX_VECTOR_LANES
    };
    if !programlet_type_matches(expected_kind, result.kind)
        || result.length == 0
        || result.length > max_length
    {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let mut stored = NameSpan::EMPTY;
    let error = store_name(tokens, name, symbols, symbol_used, &mut stored);
    if error != 0 {
        return Err(error);
    }
    let target = if let Some(index) = find_programlet_vector_slot(tokens, name, symbols, slots) {
        index
    } else {
        let mut index = 0;
        while index < slots.len() && array_at!(*slots, index).value_kind != 0 {
            index += 1;
        }
        if index == slots.len() {
            return Err(ERROR_FRAME_CAPACITY);
        }
        index
    };
    array_put!(
        slots,
        target,
        ProgramletVectorSlot {
            name_offset: stored.start as u32,
            name_length: stored.length as u32,
            value_kind: result.kind,
            length: result.length as u32,
            storage_binding: 0,
        }
    );
    write_local_vector_values(vector_values, frame_index, target, &result.values);
    Ok(())
}

pub(super) fn write_programlet_vector_lane(
    tokens: &SentenceView<'_, impl VliwWord>,
    output: SentenceField,
    lane: usize,
    value: ProgramletNumber,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &mut [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    frame_index: usize,
    working_storage: &mut WorkingStorageView<'_>,
) -> Result<(), u32> {
    let name = name_from_field(tokens, output)?;
    let index = find_programlet_vector_slot(tokens, name, symbols, slots).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let slot = array_at!(*slots, index);
    if lane >= slot.length as usize {
        return Err(ERROR_VECTOR_WIDTH);
    }
    let expected_kind = if slot.value_kind == VALUE_VECTOR_FLOAT32 {
        VALUE_FLOAT32
    } else if slot.value_kind == VALUE_VECTOR_FLOAT64 {
        VALUE_FLOAT64
    } else {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    };
    if value.kind != expected_kind {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    if slot.storage_binding != 0 {
        if expected_kind != VALUE_FLOAT32 {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        return working_storage.write_float32(slot.storage_binding as usize - 1, lane, value.bits);
    }
    let mut values = read_local_vector_values(vector_values, frame_index, index);
    let offset = lane * if expected_kind == VALUE_FLOAT64 { 2 } else { 1 };
    array_put!(&mut values, offset, value.bits);
    if expected_kind == VALUE_FLOAT64 {
        array_put!(&mut values, offset + 1, value.high);
    }
    write_local_vector_values(vector_values, frame_index, index, &values);
    Ok(())
}

pub(super) fn write_programlet_vector_result(
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    return_name: NameSpan,
    expected_kind: u32,
    result_kind: u32,
    result_length: u32,
    result_values: &[u32; RESULT_WORDS],
    slots: &mut [ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &mut [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    frame_index: usize,
    working_storage: &mut WorkingStorageView<'_>,
) -> Result<(), u32> {
    if result_kind == VALUE_STORAGE_REFERENCE {
        if !programlet_type_matches(expected_kind, result_kind) || result_length != 1 {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        let binding_index = result_values[0] as usize;
        let binding = *working_storage
            .bindings()
            .get(binding_index)
            .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        if binding.value_kind != VALUE_VECTOR_FLOAT32 || binding.length != result_values[1] {
            return Err(ERROR_MALFORMED_VECTOR);
        }
        let target = if let Some(index) =
            find_programlet_vector_slot(symbols, return_name, symbols, slots)
        {
            index
        } else {
            let mut index = 0;
            while index < slots.len() && array_at!(*slots, index).value_kind != 0 {
                index += 1;
            }
            if index == slots.len() {
                return Err(ERROR_FRAME_CAPACITY);
            }
            index
        };
        array_put!(
            slots,
            target,
            ProgramletVectorSlot {
                name_offset: return_name.start as u32,
                name_length: return_name.length as u32,
                value_kind: binding.value_kind,
                length: binding.length,
                storage_binding: result_values[0] + 1,
            }
        );
        return Ok(());
    }
    let max_length = if result_kind == VALUE_VECTOR_U16 {
        RESULT_WORDS
    } else {
        MAX_VECTOR_LANES
    };
    if !programlet_type_matches(expected_kind, result_kind)
        || result_length == 0
        || result_length as usize > max_length
    {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let target =
        if let Some(index) = find_programlet_vector_slot(symbols, return_name, symbols, slots) {
            index
        } else {
            let mut index = 0;
            while index < slots.len() && array_at!(*slots, index).value_kind != 0 {
                index += 1;
            }
            if index == slots.len() {
                return Err(ERROR_FRAME_CAPACITY);
            }
            index
        };
    array_put!(
        slots,
        target,
        ProgramletVectorSlot {
            name_offset: return_name.start as u32,
            name_length: return_name.length as u32,
            value_kind: result_kind,
            length: result_length,
            storage_binding: 0,
        }
    );
    write_local_vector_values(vector_values, frame_index, target, result_values);
    Ok(())
}
