use super::float::is_finite_f32;
#[cfg(feature = "shader-f64")]
use super::float::is_finite_f64;
use super::programlet_frame::{
    VECTOR_SOURCE_QUOTE, VECTOR_SOURCE_STORAGE, VECTOR_SOURCE_WORKING_STORAGE,
};
use super::programlet_vector_values::{
    find_programlet_vector_slot, find_working_storage_binding, programlet_field_is_vector,
    programlet_vector_argument_reference, read_programlet_vector,
    select_programlet_vector_argument_element, select_programlet_vector_element,
    write_local_vector_values, write_programlet_scalar, write_programlet_vector_lane,
};
use super::scalar_product::{PRODUCE_WORD, SCALAR_WORD};
use super::*;

const READ_VERB: u32 = TEXT_READ;

pub(super) fn is_programlet_vector_declaration(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    sentence.mood == REALIS
        && sentence.verb_length == 1
        && sentence_at!(*tokens, sentence.verb_start) == VARIABLE
}

pub(super) fn declare_programlet_vector_local(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    symbol_used: &mut usize,
    vector_slots: &mut [ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &mut [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    frame_index: usize,
    length: usize,
    working_storage: &WorkingStorageView<'_>,
) -> Result<(), u32> {
    if sentence.field_count != 2 || length == 0 || length > MAX_U16 as usize {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let name_field = sentence.field(NOMINATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let mut name = NameSpan::EMPTY;
    let mut declared_kind = 0;
    let error = typed_output_name(tokens, name_field, &mut name, &mut declared_kind);
    if error != 0 {
        return Err(error);
    }
    if declared_kind != VALUE_VECTOR_FLOAT {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let storage_binding = if length > MAX_VECTOR_LANES {
        let binding =
            find_working_storage_binding(tokens, name, working_storage).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        let descriptor = *working_storage
            .bindings()
            .get(binding)
            .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        if descriptor.value_kind != VALUE_VECTOR_FLOAT32 || descriptor.length as usize != length {
            return Err(ERROR_MALFORMED_VECTOR);
        }
        binding as u32 + 1
    } else {
        0
    };
    if let Some(existing) = find_programlet_vector_slot(tokens, name, symbols, vector_slots) {
        let slot = array_at!(*vector_slots, existing);
        if slot.length as usize == length
            && slot.value_kind == VALUE_VECTOR_FLOAT32
            && slot.storage_binding == storage_binding
        {
            return Ok(());
        }
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let mut target = 0;
    while target < vector_slots.len() && array_at!(*vector_slots, target).value_kind != 0 {
        target += 1;
    }
    if target == vector_slots.len() {
        return Err(ERROR_FRAME_CAPACITY);
    }
    let mut stored = NameSpan::EMPTY;
    let error = store_name(tokens, name, symbols, symbol_used, &mut stored);
    if error != 0 {
        return Err(error);
    }
    array_put!(
        vector_slots,
        target,
        ProgramletVectorSlot {
            name_offset: stored.start as u32,
            name_length: stored.length as u32,
            value_kind: VALUE_VECTOR_FLOAT32,
            length: length as u32,
            storage_binding,
        }
    );
    if storage_binding == 0 {
        write_local_vector_values(vector_values, frame_index, target, &[0; RESULT_WORDS]);
    }
    Ok(())
}

pub(super) fn is_programlet_dot_product_store(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    sentence.mood == DEONTIC
        && sentence.verb_length == 2
        && sentence_at!(*tokens, sentence.verb_start) == SCALAR_WORD
        && sentence_at!(*tokens, sentence.verb_start + 1) == PRODUCE_WORD
}

pub(super) fn apply_programlet_dot_product_store(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    symbol_used: &mut usize,
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    frame_index: usize,
    slots: &mut [NumericLocalSlot; MAX_PROGRAMLET_LOCAL_SLOTS],
    vector_slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &mut [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &mut WorkingStorageView<'_>,
    storage: &StorageView<'_>,
) -> Result<(), u32> {
    let has_output_lane = sentence.field(LOCATIVE).is_some();
    let has_input_position = sentence.field(SEQUENCE_WAY).is_some();
    let expected_field_count = 3 + usize::from(has_output_lane) + usize::from(has_input_position);
    if sentence.field_count != expected_field_count {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let left_field = sentence.field(ACCUSATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let right_field = sentence.field(INSTRUMENTAL).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let left_reference = programlet_vector_argument_reference(
        tokens,
        left_field,
        symbols,
        arguments,
        frame_index,
        vector_slots,
        working_storage,
        storage,
    )?;
    let right_reference = programlet_vector_argument_reference(
        tokens,
        right_field,
        symbols,
        arguments,
        frame_index,
        vector_slots,
        working_storage,
        storage,
    )?;
    if left_reference.value_kind != right_reference.value_kind {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let left_rank = if left_reference.vector_source_kind == VECTOR_SOURCE_STORAGE {
        left_reference.vector_source_frame
    } else {
        1
    };
    let right_rank = if right_reference.vector_source_kind == VECTOR_SOURCE_STORAGE {
        right_reference.vector_source_frame
    } else {
        1
    };
    if !matches!(left_rank, 1 | 2)
        || !matches!(right_rank, 1 | 2)
        || (left_rank == 2 && right_rank != 2)
    {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    if left_reference.vector_length != right_reference.vector_length {
        return Err(ERROR_VECTOR_WIDTH);
    }
    let length = left_reference.vector_length as usize;
    let output_index_field = sentence.field(LOCATIVE);
    let output_index = if let Some(field) = output_index_field {
        let mut index = ProgramletNumber::EMPTY;
        let error = resolve_programlet_value(tokens, field, symbols, arguments, slots, &mut index);
        if error != 0 {
            return Err(error);
        }
        if index.kind != VALUE_UNSIGNED {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        Some(index.bits as usize)
    } else {
        None
    };
    let left_row_index = if left_rank == 2 {
        // `atindex` (`pwoh`, Sequence-way HNUC `0x6127`) selects the first
        // dimension position in the left matrix (`zric hwet`, mathematical
        // matrix; OEWN 2025 `n:08284561-n`).
        let field = sentence.field(SEQUENCE_WAY).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        let mut index = ProgramletNumber::EMPTY;
        let error = resolve_programlet_value(tokens, field, symbols, arguments, slots, &mut index);
        if error != 0 {
            return Err(error);
        }
        if index.kind != VALUE_UNSIGNED {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        let index = index.bits as usize;
        if index >= left_reference.vector_source_length as usize {
            return Err(ERROR_VECTOR_WIDTH);
        }
        Some(index)
    } else {
        if sentence.field(SEQUENCE_WAY).is_some() {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        None
    };
    let row_index = if right_rank == 2 {
        let index = output_index.ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        if index >= right_reference.vector_source_length as usize {
            return Err(ERROR_VECTOR_WIDTH);
        }
        Some(index)
    } else {
        None
    };
    let left_small = if left_rank == 1 && length <= MAX_VECTOR_LANES {
        Some(read_programlet_vector(
            tokens,
            left_field,
            symbols,
            arguments,
            frame_index,
            vector_slots,
            vector_values,
            working_storage,
            storage,
        )?)
    } else {
        if !matches!(
            left_reference.vector_source_kind,
            VECTOR_SOURCE_QUOTE | VECTOR_SOURCE_STORAGE | VECTOR_SOURCE_WORKING_STORAGE
        ) || !matches!(
            right_reference.vector_source_kind,
            VECTOR_SOURCE_QUOTE | VECTOR_SOURCE_STORAGE | VECTOR_SOURCE_WORKING_STORAGE
        ) {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        None
    };
    let right_small = if right_rank == 1 && length <= MAX_VECTOR_LANES {
        Some(read_programlet_vector(
            tokens,
            right_field,
            symbols,
            arguments,
            frame_index,
            vector_slots,
            vector_values,
            working_storage,
            storage,
        )?)
    } else {
        None
    };
    let value = if left_reference.value_kind == VALUE_VECTOR_FLOAT32 {
        let mut sum = 0.0f32;
        let mut lane = 0;
        while lane < length {
            let left_value = select_dot_operand_element(
                tokens,
                left_reference,
                left_small,
                vector_values,
                working_storage,
                storage,
                left_row_index,
                lane,
            )?;
            let right_value = select_dot_operand_element(
                tokens,
                right_reference,
                right_small,
                vector_values,
                working_storage,
                storage,
                row_index,
                lane,
            )?;
            sum += f32::from_bits(left_value.bits) * f32::from_bits(right_value.bits);
            lane += 1;
        }
        if !is_finite_f32(sum) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        ProgramletNumber {
            bits: sum.to_bits(),
            high: 0,
            kind: VALUE_FLOAT32,
        }
    } else {
        #[cfg(not(feature = "shader-f64"))]
        return Err(ERROR_UNSUPPORTED_VECTOR);
        #[cfg(feature = "shader-f64")]
        {
            let mut sum = 0.0f64;
            let mut lane = 0;
            while lane < length {
                let left_value = select_dot_operand_element(
                    tokens,
                    left_reference,
                    left_small,
                    vector_values,
                    working_storage,
                    storage,
                    left_row_index,
                    lane,
                )?;
                let right_value = select_dot_operand_element(
                    tokens,
                    right_reference,
                    right_small,
                    vector_values,
                    working_storage,
                    storage,
                    row_index,
                    lane,
                )?;
                let left_bits = u64::from(left_value.bits) | (u64::from(left_value.high) << 32);
                let right_bits = u64::from(right_value.bits) | (u64::from(right_value.high) << 32);
                sum += f64::from_bits(left_bits) * f64::from_bits(right_bits);
                lane += 1;
            }
            if !is_finite_f64(sum) {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            let bits = sum.to_bits();
            ProgramletNumber {
                bits: bits as u32,
                high: (bits >> 32) as u32,
                kind: VALUE_FLOAT64,
            }
        }
    };
    let destination = sentence.field(DESTINATION).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    if let Some(index) = output_index {
        write_programlet_vector_lane(
            tokens,
            destination,
            index,
            value,
            symbols,
            vector_slots,
            vector_values,
            frame_index,
            working_storage,
        )
    } else {
        write_programlet_scalar(
            tokens,
            destination,
            symbols,
            symbol_used,
            VALUE_FLOAT,
            value,
            slots,
        )
    }
}

fn select_dot_operand_element(
    tokens: &SentenceView<'_, impl VliwWord>,
    reference: ProgramletArgument,
    small: Option<ProgramletVectorValue>,
    vector_values: &[u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &WorkingStorageView<'_>,
    storage: &StorageView<'_>,
    row_index: Option<usize>,
    lane: usize,
) -> Result<ProgramletNumber, u32> {
    if let Some(vector) = small {
        return match vector.kind {
            VALUE_VECTOR_FLOAT32 => Ok(ProgramletNumber {
                bits: array_at!(vector.values, lane),
                high: 0,
                kind: VALUE_FLOAT32,
            }),
            VALUE_VECTOR_FLOAT64 => {
                #[cfg(not(feature = "shader-f64"))]
                return Err(ERROR_UNSUPPORTED_VECTOR);
                #[cfg(feature = "shader-f64")]
                Ok(ProgramletNumber {
                    bits: array_at!(vector.values, lane * 2),
                    high: array_at!(vector.values, lane * 2 + 1),
                    kind: VALUE_FLOAT64,
                })
            }
            _ => Err(ERROR_UNSUPPORTED_VECTOR),
        };
    }
    select_programlet_vector_argument_element(
        tokens,
        reference,
        vector_values,
        working_storage,
        storage,
        row_index,
        lane,
    )
}

pub(super) fn is_programlet_vector_select(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    vector_slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
) -> bool {
    if sentence.mood != DEONTIC
        || sentence.verb_length != 1
        || sentence_at!(*tokens, sentence.verb_start) != READ_VERB
    {
        return false;
    }
    matches!(
        (sentence.field(PERLATIVE), sentence.field(LOCATIVE)),
        (Some(collection), Some(_))
            if programlet_field_is_vector(tokens, collection, symbols, arguments, vector_slots)
    )
}

pub(super) fn apply_programlet_vector_select(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    symbol_used: &mut usize,
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    frame_index: usize,
    slots: &mut [NumericLocalSlot; MAX_PROGRAMLET_LOCAL_SLOTS],
    vector_slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &[u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &WorkingStorageView<'_>,
    storage: &StorageView<'_>,
) -> Result<(), u32> {
    if sentence.field_count != 3 {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let mut index = ProgramletNumber::EMPTY;
    let error = resolve_programlet_value(
        tokens,
        sentence.field(LOCATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
        symbols,
        arguments,
        slots,
        &mut index,
    );
    if error != 0 {
        return Err(error);
    }
    if index.kind != VALUE_UNSIGNED {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let lane = index.bits as usize;
    let value = select_programlet_vector_element(
        tokens,
        sentence.field(PERLATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
        symbols,
        arguments,
        frame_index,
        vector_slots,
        vector_values,
        working_storage,
        storage,
        lane,
    )?;
    let expected_kind = if matches!(value.kind, VALUE_FLOAT32 | VALUE_FLOAT64) {
        VALUE_FLOAT
    } else {
        VALUE_NUMBER
    };
    write_programlet_scalar(
        tokens,
        sentence.field(DESTINATION).ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
        symbols,
        symbol_used,
        expected_kind,
        value,
        slots,
    )
}
