use super::*;

/// One normalized scalar action that can be evaluated independently of the
/// mutable programlet frame. This is the worker ABI for a ready dependency
/// wave: input values are captured before any result in the wave is committed.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProgramletDependencyAction {
    pub kind: u32,
    pub operator: u32,
    pub target_slot: u32,
    pub left_bits: u32,
    pub left_kind: u32,
    pub right_bits: u32,
}

impl ProgramletDependencyAction {
    pub const EMPTY: Self = Self {
        kind: 0,
        operator: 0,
        target_slot: 0,
        left_bits: 0,
        left_kind: 0,
        right_bits: 0,
    };
}

pub const PROGRAMLET_DEPENDENCY_ACTION_NUMBER: u32 = 1;
pub const PROGRAMLET_DEPENDENCY_ACTION_BOOLEAN_COPY: u32 = 2;

/// A worker result for one action. `error` uses the interpreter's normal
/// error code, so host and CUDA wave executors report the same failure.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProgramletDependencyActionResult {
    pub value: u32,
    pub value_kind: u32,
    pub error: u32,
}

impl ProgramletDependencyActionResult {
    pub const EMPTY: Self = Self {
        value: 0,
        value_kind: 0,
        error: 0,
    };
}

/// Evaluate a captured action without accessing a programlet frame. The
/// function is shared by the CPU reference executor and device workers.
pub fn evaluate_programlet_dependency_action(
    action: ProgramletDependencyAction,
) -> ProgramletDependencyActionResult {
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
                    error: ERROR_UNSUPPORTED,
                    ..ProgramletDependencyActionResult::EMPTY
                };
            };
            signed
                .checked_neg()
                .map(|value| (value as u32, VALUE_SIGNED))
                .ok_or(ERROR_UNSUPPORTED)
        }
        PROGRAMLET_DEPENDENCY_ACTION_NUMBER => {
            number_operator(action.operator, action.left_bits, action.right_bits)
                .map(|value| (value, VALUE_UNSIGNED))
        }
        _ => Err(ERROR_UNSUPPORTED),
    };
    match result {
        Ok((value, value_kind)) => ProgramletDependencyActionResult {
            value,
            value_kind,
            error: 0,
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
        return Err(ERROR_MALFORMED);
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
            return Err(ERROR_UNSUPPORTED);
        }
        selected_action = action;
        &selected_action
    } else {
        sentence
    };
    if sentence.verb_length != 1 {
        return Err(ERROR_MALFORMED);
    }
    let Some(destination) = sentence.field(DESTINATION) else {
        return Err(ERROR_MALFORMED);
    };
    let slots = frame_row::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index);
    let mut target_name = NameSpan::EMPTY;
    let mut target_kind = 0;
    let status = typed_output_name(tokens, destination, &mut target_name, &mut target_kind);
    if status != 0 {
        return Err(status);
    }
    let Some(target_slot) = find_local_slot(tokens, target_name, symbols, slots) else {
        return Err(ERROR_MALFORMED);
    };
    let target = array_at!(*slots, target_slot);
    let operator = sentence_at!(*tokens, sentence.verb_start);
    if operator == BOOLEAN_VERB {
        if target_kind != VALUE_BOOLEAN || target.kind != 3 {
            return Err(if target.kind == 4 {
                ERROR_CONSTANT_WRITE
            } else {
                ERROR_UNSUPPORTED
            });
        }
        let Some(source) = sentence.field(ACCUSATIVE) else {
            return Err(ERROR_MALFORMED);
        };
        let arguments = array_at!(frames.arguments, frame_index);
        let mut value = ProgramletNumber::EMPTY;
        let error =
            resolve_programlet_value(tokens, source, symbols, &arguments, slots, &mut value);
        if error != 0 {
            return Err(error);
        }
        if value.kind != VALUE_BOOLEAN {
            return Err(ERROR_UNSUPPORTED);
        }
        return Ok(ProgramletDependencyAction {
            kind: PROGRAMLET_DEPENDENCY_ACTION_BOOLEAN_COPY,
            operator,
            target_slot: target_slot as u32,
            left_bits: value.bits,
            left_kind: value.kind,
            right_bits: 0,
        });
    }
    if target_kind != VALUE_NUMBER || target.kind != 1 {
        return Err(if matches!(target.kind, 2 | 4) {
            ERROR_CONSTANT_WRITE
        } else {
            ERROR_UNSUPPORTED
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
                ERROR_UNSUPPORTED
            } else {
                ERROR_MALFORMED
            });
        }
        return Ok(ProgramletDependencyAction {
            kind: PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
            operator,
            target_slot: target_slot as u32,
            left_bits: values[0].bits,
            left_kind: values[0].kind,
            right_bits: 0,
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
                return Err(ERROR_MALFORMED);
            }
            (target.value, operands[0])
        }
        PLUS if present[0] => (operands[0], operands[1]),
        PLUS => return Err(ERROR_MALFORMED),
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
        EXPONENTIAL => return Err(ERROR_MALFORMED),
        XOR if present[0] => (
            operands[0],
            if present[3] {
                operands[3]
            } else {
                first_present_operand(present[1], operands[1], present[2], operands[2])?
            },
        ),
        XOR => return Err(ERROR_MALFORMED),
        REMAINS if present[0] => (
            operands[0],
            first_present_operand(present[1], operands[1], present[2], operands[2])?,
        ),
        REMAINS => return Err(ERROR_MALFORMED),
        _ => return Err(ERROR_UNSUPPORTED),
    };
    Ok(ProgramletDependencyAction {
        kind: PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
        operator,
        target_slot: target_slot as u32,
        left_bits,
        left_kind: VALUE_UNSIGNED,
        right_bits,
    })
}

#[inline(never)]
pub(super) fn apply_programlet_number_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
    frame_index: usize,
) -> Result<(), u32> {
    let arguments = array_at!(frames.arguments, frame_index);
    if !frame_row_is_valid::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&frames.slots, frame_index) {
        return Err(ERROR_MALFORMED);
    }
    let slots = frame_row_mut::<_, _, MAX_PROGRAMLET_LOCAL_SLOTS>(&mut frames.slots, frame_index);
    if sentence.verb_length != 1 {
        return Err(ERROR_UNSUPPORTED);
    }
    let Some(to) = sentence.field(DESTINATION) else {
        return Err(ERROR_MALFORMED);
    };
    let mut target_name = NameSpan::EMPTY;
    let name_error = name_span(tokens, to, true, &mut target_name);
    if name_error != 0 {
        return Err(name_error);
    }
    let Some(target_index) = find_local_slot(tokens, target_name, symbols, slots) else {
        return Err(ERROR_MALFORMED);
    };
    let mut target = array_at!(*slots, target_index);
    match target.kind {
        1 => {}
        2 | 4 => return Err(ERROR_CONSTANT_WRITE),
        _ => return Err(ERROR_UNSUPPORTED),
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
            return Err(ERROR_UNSUPPORTED);
        }
        if !ob_present {
            return Err(ERROR_MALFORMED);
        }
        let operand = ob_value;
        let signed = if operand.kind == VALUE_SIGNED {
            operand.bits as i32
        } else if operand.bits <= MAX_U16 {
            operand.bits as i32
        } else {
            return Err(ERROR_UNSUPPORTED);
        };
        let Some(result) = signed.checked_neg() else {
            return Err(ERROR_UNSUPPORTED);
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
                return Err(ERROR_MALFORMED);
            }
            (target.value, ob_bits)
        }
        PLUS if ob_present => (ob_bits, from_bits),
        PLUS => return Err(ERROR_MALFORMED),
        SUBTRACT if from_present && ob_present => (from_bits, ob_bits),
        SUBTRACT if ob_present => (target.value, ob_bits),
        MULTIPLY | DIVIDE => (
            first_present_operand(ob_present, ob_bits, from_present, from_bits)?,
            first_present_operand(by_present, by_bits, with_present, with_bits)?,
        ),
        EXPONENTIAL => {
            if !ob_present {
                return Err(ERROR_MALFORMED);
            }
            (
                ob_bits,
                first_present_operand(from_present, from_bits, by_present, by_bits)?,
            )
        }
        XOR => {
            if !ob_present {
                return Err(ERROR_MALFORMED);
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
                return Err(ERROR_MALFORMED);
            }
            (
                ob_bits,
                first_present_operand(from_present, from_bits, by_present, by_bits)?,
            )
        }
        _ => return Err(ERROR_UNSUPPORTED),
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
        return Err(ERROR_MALFORMED);
    };
    let mut target_name = NameSpan::EMPTY;
    let mut target_kind = 0;
    let output_error = typed_output_name(tokens, to, &mut target_name, &mut target_kind);
    if output_error != 0 {
        return Err(output_error);
    }
    if target_kind != VALUE_BOOLEAN {
        return Err(ERROR_UNSUPPORTED);
    }
    let Some(target_index) = find_local_slot(tokens, target_name, symbols, slots) else {
        return Err(ERROR_MALFORMED);
    };
    let mut target = array_at!(*slots, target_index);
    match target.kind {
        3 => {}
        4 => return Err(ERROR_CONSTANT_WRITE),
        _ => return Err(ERROR_UNSUPPORTED),
    }
    let Some(ob) = sentence.field(ACCUSATIVE) else {
        return Err(ERROR_MALFORMED);
    };
    let mut value = ProgramletNumber::EMPTY;
    let error = resolve_programlet_value(tokens, ob, symbols, arguments, slots, &mut value);
    if error != 0 {
        return Err(error);
    }
    if value.kind != VALUE_BOOLEAN {
        return Err(ERROR_UNSUPPORTED);
    }
    target.value = value.bits;
    target.value_kind = VALUE_BOOLEAN;
    array_put!(slots, target_index, target);
    Ok(())
}
