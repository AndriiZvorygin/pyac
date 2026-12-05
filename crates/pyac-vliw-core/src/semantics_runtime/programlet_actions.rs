use super::programlet_frame::{ProgramletVectorSlot, VECTOR_SOURCE_LOCAL, VECTOR_SOURCE_QUOTE};
#[cfg(feature = "shader-f64")]
use super::programlet_vector_actions::apply_f64;
use super::programlet_vector_actions::{
    EXPONENTIAL_VERB, MAXIMUM_FIRST, MAXIMUM_SECOND, MINIMUM_FIRST, MINIMUM_SECOND, apply_f32,
};
use super::programlet_vector_values::{
    ProgramletVectorValue, find_programlet_vector_slot, programlet_vector_argument_reference,
    read_programlet_float, read_programlet_vector,
};
use super::working_storage::WorkingStorageView;
use super::*;

/// One normalized scalar or inline-vector action that can be evaluated
/// independently of the mutable programlet frame. This is the worker ABI for a
/// ready dependency wave: input values are captured before wave results commit.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProgramletDependencyAction {
    pub kind: u32,
    pub operator: u32,
    pub target_slot: u32,
    pub left_bits: u32,
    pub left_kind: u32,
    pub right_bits: u32,
    pub right_high: u32,
    pub scalar_kind: u32,
    pub vector_kind: u32,
    pub vector_length: u32,
    pub left_vector: [u32; RESULT_WORDS],
    pub right_vector: [u32; RESULT_WORDS],
}

impl ProgramletDependencyAction {
    pub const EMPTY: Self = Self {
        kind: 0,
        operator: 0,
        target_slot: 0,
        left_bits: 0,
        left_kind: 0,
        right_bits: 0,
        right_high: 0,
        scalar_kind: 0,
        vector_kind: 0,
        vector_length: 0,
        left_vector: [0; RESULT_WORDS],
        right_vector: [0; RESULT_WORDS],
    };
}

pub const PROGRAMLET_DEPENDENCY_ACTION_NUMBER: u32 = 1;
pub const PROGRAMLET_DEPENDENCY_ACTION_BOOLEAN_COPY: u32 = 2;
pub const PROGRAMLET_DEPENDENCY_ACTION_VECTOR: u32 = 3;
pub const PROGRAMLET_DEPENDENCY_ACTION_TEXT: u32 = 4;

/// A worker result for one action. `error` uses the interpreter's normal
/// error code, so host and CUDA wave executors report the same failure.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProgramletDependencyActionResult {
    pub value: u32,
    pub value_kind: u32,
    pub error: u32,
    pub vector_kind: u32,
    pub vector_length: u32,
    pub vector_values: [u32; RESULT_WORDS],
}

impl ProgramletDependencyActionResult {
    pub const EMPTY: Self = Self {
        value: 0,
        value_kind: 0,
        error: 0,
        vector_kind: 0,
        vector_length: 0,
        vector_values: [0; RESULT_WORDS],
    };
}

/// Evaluate a captured action without accessing a programlet frame. The
/// function is shared by the CPU reference executor and device workers.
pub fn evaluate_programlet_dependency_action(
    action: ProgramletDependencyAction,
) -> ProgramletDependencyActionResult {
    if action.kind == PROGRAMLET_DEPENDENCY_ACTION_VECTOR {
        return evaluate_programlet_vector_dependency_action(action);
    }
    if action.kind == PROGRAMLET_DEPENDENCY_ACTION_TEXT {
        return ProgramletDependencyActionResult {
            value: action.left_bits,
            value_kind: VALUE_UNSIGNED,
            ..ProgramletDependencyActionResult::EMPTY
        };
    }
    let result = match action.kind {
        PROGRAMLET_DEPENDENCY_ACTION_BOOLEAN_COPY
            if action.operator == BOOLEAN_VERB && action.left_kind == VALUE_BOOLEAN =>
        {
            Ok((action.left_bits, VALUE_BOOLEAN))
        }
        PROGRAMLET_DEPENDENCY_ACTION_NUMBER if action.operator == INVERT => {
            let signed = if action.left_kind == VALUE_SIGNED {
                action.left_bits as i32
            } else if action.left_bits <= MAX_U16 {
                action.left_bits as i32
            } else {
                return ProgramletDependencyActionResult {
                    error: ERROR_UNSUPPORTED_PROGRAM,
                    ..ProgramletDependencyActionResult::EMPTY
                };
            };
            signed
                .checked_neg()
                .map(|value| (value as u32, VALUE_SIGNED))
                .ok_or(ERROR_UNSUPPORTED_PROGRAM)
        }
        PROGRAMLET_DEPENDENCY_ACTION_NUMBER => {
            number_operator(action.operator, action.left_bits, action.right_bits)
                .map(|value| (value, VALUE_UNSIGNED))
        }
        _ => Err(ERROR_UNSUPPORTED_PROGRAM),
    };
    match result {
        Ok((value, value_kind)) => ProgramletDependencyActionResult {
            value,
            value_kind,
            ..ProgramletDependencyActionResult::EMPTY
        },
        Err(error) => ProgramletDependencyActionResult {
            error,
            ..ProgramletDependencyActionResult::EMPTY
        },
    }
}

/// True when a sentence is a text length or indexed text-read action.
///
/// **read**, Pyac `tyac` (*read*), retrieves one Unicode scalar at its
/// Sequence-way `atindex` position. **length**, Pyac `dvis lyan` (*length*),
/// counts Unicode scalar values in the source text.
pub(super) fn is_supported_text_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    let is_read =
        sentence.verb_length == 1 && sentence_at!(*tokens, sentence.verb_start) == TEXT_READ;
    let is_length = sentence.verb_length == 2
        && sentence_at!(*tokens, sentence.verb_start) == TEXT_LENGTH_FIRST
        && sentence_at!(*tokens, sentence.verb_start + 1) == TEXT_LENGTH_SECOND;
    if !is_read && !is_length {
        return false;
    }
    let Some(source) = sentence.field(SOURCE) else {
        return false;
    };
    let Some(destination) = sentence.field(DESTINATION) else {
        return false;
    };
    if source.length < 2 || sentence_at!(*tokens, source.start) != TEXT_QUOTE {
        return false;
    }
    let count = sentence_at!(*tokens, source.start + 1) as usize;
    if source.length != count + 2 {
        return false;
    }
    if is_read {
        let Some(index) = sentence.field(SEQUENCE_WAY) else {
            return false;
        };
        if super::programlet_values::number_value(tokens, index).is_err() {
            return false;
        }
    } else if sentence.field(SEQUENCE_WAY).is_some() {
        return false;
    }
    let mut target_name = NameSpan::EMPTY;
    let mut target_kind = 0;
    typed_output_name(tokens, destination, &mut target_name, &mut target_kind) == 0
        && target_kind == VALUE_NUMBER
        && sentence.field_count == if is_read { 3 } else { 2 }
        && sentence.fields[..sentence.field_count]
            .iter()
            .all(|field| matches!(field.role, SOURCE | SEQUENCE_WAY | DESTINATION))
}

fn text_action_value(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> Result<u32, u32> {
    let source = sentence.field(SOURCE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    if source.length < 2 || sentence_at!(*tokens, source.start) != TEXT_QUOTE {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let units = sentence_at!(*tokens, source.start + 1) as usize;
    if source.length != units + 2 {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let selected = if sentence.verb_length == 1 {
        let index = sentence.field(SEQUENCE_WAY).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        Some(super::programlet_values::number_value(tokens, index)? as usize)
    } else {
        None
    };
    let mut unit_index = 0usize;
    let mut codepoint_index = 0usize;
    let mut selected_value = None;
    while unit_index < units {
        let first = sentence_at!(*tokens, source.start + 2 + unit_index) as u16;
        let scalar = if (0xd800..=0xdbff).contains(&first) {
            if unit_index + 1 >= units {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            let second = sentence_at!(*tokens, source.start + 3 + unit_index) as u16;
            if !(0xdc00..=0xdfff).contains(&second) {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            unit_index += 2;
            0x10000 + ((u32::from(first - 0xd800) << 10) | u32::from(second - 0xdc00))
        } else if (0xdc00..=0xdfff).contains(&first) {
            return Err(ERROR_MALFORMED_PROGRAM);
        } else {
            unit_index += 1;
            u32::from(first)
        };
        if selected == Some(codepoint_index) {
            selected_value = Some(scalar);
        }
        codepoint_index += 1;
    }
    if selected.is_some() {
        selected_value.ok_or(ERROR_MALFORMED_PROGRAM)
    } else {
        Ok(codepoint_index as u32)
    }
}

fn evaluate_programlet_vector_dependency_action(
    action: ProgramletDependencyAction,
) -> ProgramletDependencyActionResult {
    if action.vector_length == 0 || action.vector_length as usize > MAX_VECTOR_LANES {
        return ProgramletDependencyActionResult {
            error: ERROR_VECTOR_WIDTH,
            ..ProgramletDependencyActionResult::EMPTY
        };
    }
    let left = ProgramletVectorValue {
        kind: action.vector_kind,
        length: action.vector_length as usize,
        values: action.left_vector,
    };
    let vector_operand = matches!(action.operator, PLUS | MAXIMUM_FIRST | MINIMUM_FIRST);
    let other = vector_operand.then_some(ProgramletVectorValue {
        kind: action.vector_kind,
        length: action.vector_length as usize,
        values: action.right_vector,
    });
    let scalar = if vector_operand || action.operator == EXPONENTIAL_VERB {
        None
    } else {
        Some(ProgramletNumber {
            bits: action.right_bits,
            high: action.right_high,
            kind: action.scalar_kind,
        })
    };
    let result = if action.vector_kind == VALUE_VECTOR_FLOAT32 {
        apply_f32(&left, scalar, other.as_ref(), action.operator)
    } else {
        #[cfg(feature = "shader-f64")]
        if action.vector_kind == VALUE_VECTOR_FLOAT64 {
            apply_f64(&left, scalar, other.as_ref(), action.operator)
        } else {
            Err(ERROR_UNSUPPORTED_PROGRAM)
        }
        #[cfg(not(feature = "shader-f64"))]
        Err(ERROR_UNSUPPORTED_PROGRAM)
    };
    match result {
        Ok(vector) => ProgramletDependencyActionResult {
            vector_kind: vector.kind,
            vector_length: vector.length as u32,
            vector_values: vector.values,
            ..ProgramletDependencyActionResult::EMPTY
        },
        Err(error) => ProgramletDependencyActionResult {
            error,
            ..ProgramletDependencyActionResult::EMPTY
        },
    }
}

/// Capture one supported sentence's case-resolved operands and output slot.
/// Case roles are interpreted by the existing numeric action semantics; this
/// representation contains only the resulting values and destination.
pub(super) fn prepare_programlet_dependency_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &ProgramletStack,
    frame_index: usize,
) -> Result<ProgramletDependencyAction, u32> {
    if frame_index >= MAX_PROGRAMLET_CALL_DEPTH
        || !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index)
    {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let selected_action;
    let sentence = if contains_marked_token(tokens, CONDITIONAL) {
        let arguments = array_at!(frames.arguments, frame_index);
        let slots = frame_row::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index);
        let mut has_selected_action = false;
        let mut action = ParsedSentence::empty();
        let branch_error = programlet_branch(
            tokens,
            symbols,
            &arguments,
            slots,
            &mut action,
            &mut has_selected_action,
        );
        if branch_error != 0 {
            return Err(branch_error);
        }
        if !has_selected_action {
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        }
        selected_action = action;
        &selected_action
    } else {
        sentence
    };
    if sentence.verb_length == 0 {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let Some(destination) = sentence.field(DESTINATION) else {
        return Err(ERROR_MALFORMED_PROGRAM);
    };
    let slots = frame_row::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index);
    let mut target_name = NameSpan::EMPTY;
    let mut target_kind = 0;
    let status = typed_output_name(tokens, destination, &mut target_name, &mut target_kind);
    if status != 0 {
        return Err(status);
    }
    let operator = sentence_at!(*tokens, sentence.verb_start);
    if is_supported_text_action(sentence, tokens) {
        let Some(target_slot) = find_local_slot(tokens, target_name, symbols, slots) else {
            return Err(ERROR_MALFORMED_PROGRAM);
        };
        let target = array_at!(*slots, target_slot);
        if target.kind != 1 {
            return Err(if matches!(target.kind, 2 | 4) {
                ERROR_CONSTANT_WRITE
            } else {
                ERROR_UNSUPPORTED_PROGRAM
            });
        }
        return Ok(ProgramletDependencyAction {
            kind: PROGRAMLET_DEPENDENCY_ACTION_TEXT,
            operator,
            target_slot: target_slot as u32,
            left_bits: text_action_value(sentence, tokens)?,
            left_kind: VALUE_UNSIGNED,
            ..ProgramletDependencyAction::EMPTY
        });
    }
    if target_kind == VALUE_VECTOR_FLOAT {
        return prepare_programlet_vector_dependency_action(
            sentence,
            tokens,
            symbols,
            frames,
            frame_index,
            target_name,
            operator,
        );
    }
    if sentence.verb_length != 1 {
        return Err(ERROR_UNSUPPORTED_PROGRAM);
    }
    let Some(target_slot) = find_local_slot(tokens, target_name, symbols, slots) else {
        return Err(ERROR_MALFORMED_PROGRAM);
    };
    let target = array_at!(*slots, target_slot);
    if operator == BOOLEAN_VERB {
        if target_kind != VALUE_BOOLEAN || target.kind != 3 {
            return Err(if target.kind == 4 {
                ERROR_CONSTANT_WRITE
            } else {
                ERROR_UNSUPPORTED_PROGRAM
            });
        }
        let Some(source) = sentence.field(ACCUSATIVE) else {
            return Err(ERROR_MALFORMED_PROGRAM);
        };
        let arguments = array_at!(frames.arguments, frame_index);
        let mut value = ProgramletNumber::EMPTY;
        let error =
            resolve_programlet_value(tokens, source, symbols, &arguments, slots, &mut value);
        if error != 0 {
            return Err(error);
        }
        if value.kind != VALUE_BOOLEAN {
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        }
        return Ok(ProgramletDependencyAction {
            kind: PROGRAMLET_DEPENDENCY_ACTION_BOOLEAN_COPY,
            operator,
            target_slot: target_slot as u32,
            left_bits: value.bits,
            left_kind: value.kind,
            right_bits: 0,
            ..ProgramletDependencyAction::EMPTY
        });
    }
    if target_kind != VALUE_NUMBER || target.kind != 1 {
        return Err(if matches!(target.kind, 2 | 4) {
            ERROR_CONSTANT_WRITE
        } else {
            ERROR_UNSUPPORTED_PROGRAM
        });
    }

    let ob = sentence.field(ACCUSATIVE);
    let from = sentence.field(SOURCE);
    let by = sentence.field(INSTRUMENTAL);
    let with = sentence.field(COMITATIVE);
    let present = [ob.is_some(), from.is_some(), by.is_some(), with.is_some()];
    let fields = [ob, from, by, with];
    let arguments = array_at!(frames.arguments, frame_index);
    let mut values = [ProgramletNumber::EMPTY; 4];
    let mut index = 0;
    while index < fields.len() {
        if let Some(field) = fields[index] {
            let error = read_optional_programlet_number(
                true,
                field,
                tokens,
                symbols,
                &arguments,
                slots,
                &mut values[index],
            );
            if error != 0 {
                return Err(error);
            }
        }
        index += 1;
    }
    if operator == INVERT {
        if present[1..].iter().any(|present| *present) || !present[0] {
            return Err(if present[0] {
                ERROR_UNSUPPORTED_PROGRAM
            } else {
                ERROR_MALFORMED_PROGRAM
            });
        }
        return Ok(ProgramletDependencyAction {
            kind: PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
            operator,
            target_slot: target_slot as u32,
            left_bits: values[0].bits,
            left_kind: values[0].kind,
            right_bits: 0,
            ..ProgramletDependencyAction::EMPTY
        });
    }

    let mut operands = [0; 4];
    index = 0;
    while index < operands.len() {
        operands[index] = unsigned_programlet_operand(present[index], values[index])?;
        index += 1;
    }
    let (left_bits, right_bits) = match operator {
        PLUS if !present[1] => {
            if !present[0] {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            (target.value, operands[0])
        }
        PLUS if present[0] => (operands[0], operands[1]),
        PLUS => return Err(ERROR_MALFORMED_PROGRAM),
        SUBTRACT if present[1] && present[0] => (operands[1], operands[0]),
        SUBTRACT if present[0] => (target.value, operands[0]),
        MULTIPLY | DIVIDE => (
            first_present_operand(present[0], operands[0], present[1], operands[1])?,
            first_present_operand(present[2], operands[2], present[3], operands[3])?,
        ),
        EXPONENTIAL if present[0] => (
            operands[0],
            first_present_operand(present[1], operands[1], present[2], operands[2])?,
        ),
        EXPONENTIAL => return Err(ERROR_MALFORMED_PROGRAM),
        XOR if present[0] => (
            operands[0],
            if present[3] {
                operands[3]
            } else {
                first_present_operand(present[1], operands[1], present[2], operands[2])?
            },
        ),
        XOR => return Err(ERROR_MALFORMED_PROGRAM),
        REMAINS if present[0] => (
            operands[0],
            first_present_operand(present[1], operands[1], present[2], operands[2])?,
        ),
        REMAINS => return Err(ERROR_MALFORMED_PROGRAM),
        _ => return Err(ERROR_UNSUPPORTED_PROGRAM),
    };
    Ok(ProgramletDependencyAction {
        kind: PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
        operator,
        target_slot: target_slot as u32,
        left_bits,
        left_kind: VALUE_UNSIGNED,
        right_bits,
        ..ProgramletDependencyAction::EMPTY
    })
}

fn prepare_programlet_vector_dependency_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &ProgramletStack,
    frame_index: usize,
    target_name: NameSpan,
    operator: u32,
) -> Result<ProgramletDependencyAction, u32> {
    let (expected_verb_length, expected_second) = match operator {
        MAXIMUM_FIRST => (2, MAXIMUM_SECOND),
        MINIMUM_FIRST => (2, MINIMUM_SECOND),
        _ => (1, 0),
    };
    if sentence.verb_length != expected_verb_length
        || (expected_verb_length == 2
            && sentence_at!(*tokens, sentence.verb_start + 1) != expected_second)
    {
        return Err(ERROR_UNSUPPORTED_PROGRAM);
    }

    let vector_slots = programlet_vector_slots(frames, frame_index);
    let target_slot = find_programlet_vector_slot(tokens, target_name, symbols, &vector_slots)
        .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let target = array_at!(vector_slots, target_slot);
    if target.storage_binding != 0
        || target.length == 0
        || target.length as usize > MAX_VECTOR_LANES
        || !matches!(
            target.value_kind,
            VALUE_VECTOR_FLOAT32 | VALUE_VECTOR_FLOAT64
        )
    {
        return Err(ERROR_UNSUPPORTED_PROGRAM);
    }

    let source = sentence.field(SOURCE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let arguments = array_at!(frames.arguments, frame_index);
    let mut empty_payload = [0u32; 0];
    let working_storage = WorkingStorageView::new(&[], &[], &mut empty_payload);
    let source_vector = read_programlet_vector(
        tokens,
        source,
        symbols,
        &arguments,
        frame_index,
        &vector_slots,
        &frames.vector_values,
        &working_storage,
        &super::StorageView::EMPTY,
    )?;
    if source_vector.kind != target.value_kind || source_vector.length != target.length as usize {
        return Err(if source_vector.kind != target.value_kind {
            ERROR_UNSUPPORTED_PROGRAM
        } else {
            ERROR_VECTOR_WIDTH
        });
    }

    let vector_operand = matches!(operator, PLUS | MAXIMUM_FIRST | MINIMUM_FIRST);
    let mut right_vector = ProgramletVectorValue {
        kind: source_vector.kind,
        length: source_vector.length,
        values: [0; RESULT_WORDS],
    };
    let mut right = ProgramletNumber::EMPTY;
    if vector_operand {
        let field = sentence.field(COMITATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        right_vector = read_programlet_vector(
            tokens,
            field,
            symbols,
            &arguments,
            frame_index,
            &vector_slots,
            &frames.vector_values,
            &working_storage,
            &super::StorageView::EMPTY,
        )?;
        if right_vector.kind != source_vector.kind || right_vector.length != source_vector.length {
            return Err(if right_vector.kind != source_vector.kind {
                ERROR_UNSUPPORTED_PROGRAM
            } else {
                ERROR_VECTOR_WIDTH
            });
        }
    } else if operator != EXPONENTIAL_VERB {
        let field = sentence.field(COMITATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        right = read_programlet_float(
            tokens,
            field,
            symbols,
            &arguments,
            frame_row::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index),
        )?;
        let expected_scalar_kind = if source_vector.kind == VALUE_VECTOR_FLOAT32 {
            VALUE_FLOAT32
        } else {
            VALUE_FLOAT64
        };
        if right.kind != expected_scalar_kind {
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        }
    }

    Ok(ProgramletDependencyAction {
        kind: PROGRAMLET_DEPENDENCY_ACTION_VECTOR,
        operator,
        target_slot: target_slot as u32,
        right_bits: right.bits,
        right_high: right.high,
        scalar_kind: right.kind,
        vector_kind: source_vector.kind,
        vector_length: source_vector.length as u32,
        left_vector: source_vector.values,
        right_vector: right_vector.values,
        ..ProgramletDependencyAction::EMPTY
    })
}

/// Reject vector dependencies that need storage-backed reads or writes before
/// the scheduler mutates any frame state. Those remain on the ordinary vector
/// interpreter path.
pub(super) fn programlet_vector_dependency_is_inline(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &ProgramletStack,
    frame_index: usize,
) -> bool {
    if sentence.verb_length == 0
        || !super::dependency_normalizer::is_supported_vector_local_action(
            sentence,
            tokens,
            sentence_at!(*tokens, sentence.verb_start),
        )
    {
        return false;
    }
    if frame_index >= MAX_PROGRAMLET_CALL_DEPTH {
        return false;
    }
    let Some(destination) = sentence.field(DESTINATION) else {
        return false;
    };
    let mut target_name = NameSpan::EMPTY;
    let mut target_kind = 0;
    if typed_output_name(tokens, destination, &mut target_name, &mut target_kind) != 0
        || target_kind != VALUE_VECTOR_FLOAT
    {
        return false;
    }
    let vector_slots = programlet_vector_slots(frames, frame_index);
    let Some(target_index) =
        find_programlet_vector_slot(tokens, target_name, symbols, &vector_slots)
    else {
        return false;
    };
    let target = array_at!(vector_slots, target_index);
    if target.storage_binding != 0
        || target.length == 0
        || target.length as usize > MAX_VECTOR_LANES
        || !matches!(
            target.value_kind,
            VALUE_VECTOR_FLOAT32 | VALUE_VECTOR_FLOAT64
        )
    {
        return false;
    }

    let arguments = array_at!(frames.arguments, frame_index);
    let mut empty_payload = [0u32; 0];
    let working_storage = WorkingStorageView::new(&[], &[], &mut empty_payload);
    let inline_vector = |field: SentenceField| {
        let Ok(argument) = programlet_vector_argument_reference(
            tokens,
            field,
            symbols,
            &arguments,
            frame_index,
            &vector_slots,
            &working_storage,
            &super::StorageView::EMPTY,
        ) else {
            return false;
        };
        argument.vector_length != 0
            && argument.vector_length as usize <= MAX_VECTOR_LANES
            && argument.vector_length == target.length
            && argument.value_kind == target.value_kind
            && matches!(
                argument.vector_source_kind,
                VECTOR_SOURCE_LOCAL | VECTOR_SOURCE_QUOTE
            )
    };
    let Some(source) = sentence.field(SOURCE) else {
        return false;
    };
    if !inline_vector(source) {
        return false;
    }
    let operator = sentence_at!(*tokens, sentence.verb_start);
    if matches!(operator, PLUS | MAXIMUM_FIRST | MINIMUM_FIRST) {
        return sentence.field(COMITATIVE).is_some_and(inline_vector);
    }
    if operator == EXPONENTIAL_VERB {
        return true;
    }
    let Some(comitative) = sentence.field(COMITATIVE) else {
        return false;
    };
    read_programlet_float(
        tokens,
        comitative,
        symbols,
        &arguments,
        frame_row::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index),
    )
    .is_ok_and(|scalar| {
        scalar.kind
            == if target.value_kind == VALUE_VECTOR_FLOAT32 {
                VALUE_FLOAT32
            } else {
                VALUE_FLOAT64
            }
    })
}

fn programlet_vector_slots(
    frames: &ProgramletStack,
    frame_index: usize,
) -> [ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS] {
    let mut slots = [ProgramletVectorSlot::EMPTY; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS];
    if frame_index >= MAX_PROGRAMLET_CALL_DEPTH {
        return slots;
    }
    let base = frame_index * MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS;
    let mut index = 0usize;
    while index < MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS {
        slots[index] = programlet_vector_slot_at(frames, base + index);
        index += 1;
    }
    slots
}

pub(super) fn programlet_vector_slot_at(
    frames: &ProgramletStack,
    flat_index: usize,
) -> ProgramletVectorSlot {
    if flat_index >= frames.vector_slots.len() {
        return ProgramletVectorSlot::EMPTY;
    }
    #[cfg(target_arch = "spirv")]
    {
        super::fixed_array_read(&frames.vector_slots, flat_index).value
    }
    #[cfg(not(target_arch = "spirv"))]
    {
        frames.vector_slots[flat_index]
    }
}

#[inline(never)]
pub(super) fn apply_programlet_number_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    frame_index: usize,
) -> Result<(), u32> {
    if is_supported_text_action(sentence, tokens) {
        if frame_index >= MAX_PROGRAMLET_CALL_DEPTH
            || !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index)
        {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        let destination = sentence.field(DESTINATION).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        let mut target_name = NameSpan::EMPTY;
        let mut target_kind = 0;
        let status = typed_output_name(tokens, destination, &mut target_name, &mut target_kind);
        if status != 0 {
            return Err(status);
        }
        if target_kind != VALUE_NUMBER {
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        }
        let value = text_action_value(sentence, tokens)?;
        let slots =
            frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&mut frames.slots, frame_index);
        let Some(target_index) = find_local_slot(tokens, target_name, symbols, slots) else {
            return Err(ERROR_MALFORMED_PROGRAM);
        };
        let mut target = array_at!(*slots, target_index);
        if target.kind != 1 {
            return Err(if matches!(target.kind, 2 | 4) {
                ERROR_CONSTANT_WRITE
            } else {
                ERROR_UNSUPPORTED_PROGRAM
            });
        }
        target.value = value;
        target.value_kind = VALUE_UNSIGNED;
        array_put!(slots, target_index, target);
        return Ok(());
    }
    let arguments = array_at!(frames.arguments, frame_index);
    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index) {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&mut frames.slots, frame_index);
    if sentence.verb_length != 1 {
        return Err(ERROR_UNSUPPORTED_PROGRAM);
    }
    let Some(to) = sentence.field(DESTINATION) else {
        return Err(ERROR_MALFORMED_PROGRAM);
    };
    let mut target_name = NameSpan::EMPTY;
    let name_error = name_span(tokens, to, true, &mut target_name);
    if name_error != 0 {
        return Err(name_error);
    }
    let Some(target_index) = find_local_slot(tokens, target_name, symbols, slots) else {
        return Err(ERROR_MALFORMED_PROGRAM);
    };
    let mut target = array_at!(*slots, target_index);
    match target.kind {
        1 => {}
        2 | 4 => return Err(ERROR_CONSTANT_WRITE),
        _ => return Err(ERROR_UNSUPPORTED_PROGRAM),
    }

    let ob = sentence.field(ACCUSATIVE);
    let from = sentence.field(SOURCE);
    let by = sentence.field(INSTRUMENTAL);
    let with = sentence.field(COMITATIVE);
    let mut ob_value = ProgramletNumber::EMPTY;
    let mut from_value = ProgramletNumber::EMPTY;
    let mut by_value = ProgramletNumber::EMPTY;
    let mut with_value = ProgramletNumber::EMPTY;
    let ob_present = ob.is_some();
    let from_present = from.is_some();
    let by_present = by.is_some();
    let with_present = with.is_some();
    let mut operand_index = 0;
    while operand_index < 4 {
        let field = match operand_index {
            0 => ob,
            1 => from,
            2 => by,
            _ => with,
        };
        if let Some(field) = field {
            let mut value = ProgramletNumber::EMPTY;
            let error = read_optional_programlet_number(
                true, field, tokens, symbols, &arguments, slots, &mut value,
            );
            if error != 0 {
                return Err(error);
            }
            match operand_index {
                0 => ob_value = value,
                1 => from_value = value,
                2 => by_value = value,
                _ => with_value = value,
            }
        }
        operand_index += 1;
    }
    let operator = sentence_at!(*tokens, sentence.verb_start);

    if operator == INVERT {
        if from_present || by_present || with_present {
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        }
        if !ob_present {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        let operand = ob_value;
        let signed = if operand.kind == VALUE_SIGNED {
            operand.bits as i32
        } else if operand.bits <= MAX_U16 {
            operand.bits as i32
        } else {
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        };
        let Some(result) = signed.checked_neg() else {
            return Err(ERROR_UNSUPPORTED_PROGRAM);
        };
        target.value = result as u32;
        target.value_kind = VALUE_SIGNED;
        array_put!(slots, target_index, target);
        return Ok(());
    }

    let ob_bits = unsigned_programlet_operand(ob_present, ob_value)?;
    let from_bits = unsigned_programlet_operand(from_present, from_value)?;
    let by_bits = unsigned_programlet_operand(by_present, by_value)?;
    let with_bits = unsigned_programlet_operand(with_present, with_value)?;

    let (left, right) = match operator {
        PLUS if !from_present => {
            if !ob_present {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            (target.value, ob_bits)
        }
        PLUS if ob_present => (ob_bits, from_bits),
        PLUS => return Err(ERROR_MALFORMED_PROGRAM),
        SUBTRACT if from_present && ob_present => (from_bits, ob_bits),
        SUBTRACT if ob_present => (target.value, ob_bits),
        MULTIPLY | DIVIDE => (
            first_present_operand(ob_present, ob_bits, from_present, from_bits)?,
            first_present_operand(by_present, by_bits, with_present, with_bits)?,
        ),
        EXPONENTIAL => {
            if !ob_present {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            (
                ob_bits,
                first_present_operand(from_present, from_bits, by_present, by_bits)?,
            )
        }
        XOR => {
            if !ob_present {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            (
                ob_bits,
                if with_present {
                    with_bits
                } else {
                    first_present_operand(from_present, from_bits, by_present, by_bits)?
                },
            )
        }
        REMAINS => {
            if !ob_present {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            (
                ob_bits,
                first_present_operand(from_present, from_bits, by_present, by_bits)?,
            )
        }
        _ => return Err(ERROR_UNSUPPORTED_PROGRAM),
    };
    target.value = number_operator(operator, left, right)?;
    target.value_kind = VALUE_UNSIGNED;
    array_put!(slots, target_index, target);
    Ok(())
}

#[inline(never)]
pub(super) fn apply_programlet_boolean_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    slots: &mut [NumericLocalSlot; MAX_PROGRAMLET_LOCAL_SLOTS],
) -> Result<(), u32> {
    let Some(to) = sentence.field(DESTINATION) else {
        return Err(ERROR_MALFORMED_PROGRAM);
    };
    let mut target_name = NameSpan::EMPTY;
    let mut target_kind = 0;
    let output_error = typed_output_name(tokens, to, &mut target_name, &mut target_kind);
    if output_error != 0 {
        return Err(output_error);
    }
    if target_kind != VALUE_BOOLEAN {
        return Err(ERROR_UNSUPPORTED_PROGRAM);
    }
    let Some(target_index) = find_local_slot(tokens, target_name, symbols, slots) else {
        return Err(ERROR_MALFORMED_PROGRAM);
    };
    let mut target = array_at!(*slots, target_index);
    match target.kind {
        3 => {}
        4 => return Err(ERROR_CONSTANT_WRITE),
        _ => return Err(ERROR_UNSUPPORTED_PROGRAM),
    }
    let Some(ob) = sentence.field(ACCUSATIVE) else {
        return Err(ERROR_MALFORMED_PROGRAM);
    };
    let mut value = ProgramletNumber::EMPTY;
    let error = resolve_programlet_value(tokens, ob, symbols, arguments, slots, &mut value);
    if error != 0 {
        return Err(error);
    }
    if value.kind != VALUE_BOOLEAN {
        return Err(ERROR_UNSUPPORTED_PROGRAM);
    }
    target.value = value.bits;
    target.value_kind = VALUE_BOOLEAN;
    array_put!(slots, target_index, target);
    Ok(())
}

#[cfg(test)]
mod text_action_tests {
    use super::*;

    fn parse_runtime_sentence(source: &str) -> (std::vec::Vec<u32>, usize, ParsedSentence) {
        let mut codelets = std::vec![[0u32; crate::text_encode::CODELET_WIDTH]; 8];
        let codelet_count = crate::text_encode::encode_sentence(source, &mut codelets)
            .expect("Pyash source encodes");
        let words = codelets[..codelet_count]
            .iter()
            .flat_map(|codelet| codelet.iter().copied())
            .collect::<std::vec::Vec<_>>();
        let (token_count, next_codelet) =
            collect_sentence(&words, codelet_count, 0).expect("sentence collects");
        assert_eq!(next_codelet, codelet_count);
        let tokens = SentenceView::new(&words, 0, token_count);
        let mut sentence = ParsedSentence::empty();
        assert_eq!(parse_sentence(&tokens, &mut sentence), 0);
        (words, token_count, sentence)
    }

    /// **text**, Pyac key `tyeh`; **read**, Pyac key `tyac`.
    #[test]
    fn indexed_read_keeps_a_clause_marker_inside_a_wide_text_quote_as_data() {
        let source = "tyeh \"abcdefghijklmno\" so do zron pwoh do gi hnap ma tyac tu";
        let mut codelets = std::vec![[0u32; crate::text_encode::CODELET_WIDTH]; 8];
        let codelet_count = crate::text_encode::encode_sentence(source, &mut codelets)
            .expect("Pyash source encodes");
        let raw_text = codelets[..codelet_count]
            .iter_mut()
            .find(|codelet| codelet[0] == u32::from(b'a'))
            .expect("wide text starts a raw codelet");
        raw_text[0] = DEPENDENT_CLAUSE;
        let words = codelets[..codelet_count]
            .iter()
            .flat_map(|codelet| codelet.iter().copied())
            .collect::<std::vec::Vec<_>>();
        let (token_count, next_codelet) =
            collect_sentence(&words, codelet_count, 0).expect("sentence collects");
        assert_eq!(next_codelet, codelet_count);
        let mut sentence = ParsedSentence::empty();
        let tokens = SentenceView::new(&words, 0, token_count);
        assert_eq!(parse_sentence(&tokens, &mut sentence), 0);
        let tokens = SentenceView::new(&words, 0, token_count);
        assert!(is_supported_text_action(&sentence, &tokens));
        assert_eq!(text_action_value(&sentence, &tokens), Ok(0x257e));
    }

    #[test]
    fn text_length_counts_a_surrogate_pair_as_one_code_point() {
        let (words, token_count, sentence) =
            parse_runtime_sentence("tyeh \"abcdefghijklmn😀\" so do gi hnap ma dvis lyan tu");
        let tokens = SentenceView::new(&words, 0, token_count);
        assert!(is_supported_text_action(&sentence, &tokens));
        assert_eq!(text_action_value(&sentence, &tokens), Ok(15));
    }
}
