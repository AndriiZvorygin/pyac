use super::float::is_finite_f32;
#[cfg(feature = "shader-f64")]
use super::float::is_finite_f64;
use super::programlet_frame::{
    VECTOR_SOURCE_QUOTE, VECTOR_SOURCE_STORAGE, VECTOR_SOURCE_WORKING_STORAGE,
};
use super::programlet_vector_values::{
    find_programlet_vector_slot, programlet_vector_argument_reference,
    select_programlet_vector_argument_element,
};
use super::*;

#[path = "programlet_vector_actions/float_math.rs"]
mod float_math;
use float_math::exp_f32;
#[cfg(feature = "shader-f64")]
use float_math::exp_f64;

pub(super) const SUBTRACT_VERB: u32 = 0xabd2;
pub(super) const EXPONENTIAL_VERB: u32 = 0x8c29;
pub(super) const DIVIDE_VERB: u32 = 0x8893;
const SUM_VERB: u32 = 0xbc8a;

struct ProgramletF32ArgumentInput<'tokens, 'borrow, 'working, 'storage, W: VliwWord> {
    tokens: SentenceView<'tokens, W>,
    argument: ProgramletArgument,
    vector_values: &'borrow [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &'borrow WorkingStorageView<'working>,
    storage: StorageView<'storage>,
}

impl<W: VliwWord> ProgramletF32Input for ProgramletF32ArgumentInput<'_, '_, '_, '_, W> {
    fn length(&self) -> usize {
        self.argument.vector_length as usize
    }

    fn lane_bits(&self, lane: usize) -> Result<u32, u32> {
        let value = select_programlet_vector_argument_element(
            &self.tokens,
            self.argument,
            self.vector_values,
            self.working_storage,
            &self.storage,
            None,
            lane,
        )?;
        if value.kind != VALUE_FLOAT32 {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        if value.bits & 0x7f80_0000 == 0x7f80_0000 {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        Ok(value.bits)
    }
}

#[cfg(feature = "shader-f64")]
struct ProgramletF64ArgumentInput<'tokens, 'borrow, 'working, 'storage, W: VliwWord> {
    tokens: SentenceView<'tokens, W>,
    argument: ProgramletArgument,
    vector_values: &'borrow [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &'borrow WorkingStorageView<'working>,
    storage: StorageView<'storage>,
}

#[cfg(feature = "shader-f64")]
impl<W: VliwWord> ProgramletF64ArgumentInput<'_, '_, '_, '_, W> {
    fn length(&self) -> usize {
        self.argument.vector_length as usize
    }

    fn lane_bits(&self, lane: usize) -> Result<u64, u32> {
        let value = select_programlet_vector_argument_element(
            &self.tokens,
            self.argument,
            self.vector_values,
            self.working_storage,
            &self.storage,
            None,
            lane,
        )?;
        if value.kind != VALUE_FLOAT64 {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        let bits = u64::from(value.bits) | (u64::from(value.high) << 32);
        if !f64::from_bits(bits).is_finite() {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        Ok(bits)
    }
}

#[cfg(feature = "shader-f64")]
impl<W: VliwWord> ProgramletF64Input for ProgramletF64ArgumentInput<'_, '_, '_, '_, W> {
    fn length(&self) -> usize {
        self.argument.vector_length as usize
    }

    fn lane_bits(&self, lane: usize) -> Result<u64, u32> {
        ProgramletF64ArgumentInput::lane_bits(self, lane)
    }
}

struct ProgramletF32ArgumentMap<'tokens, 'borrow, 'view, 'working, 'external, W: VliwWord> {
    tokens: SentenceView<'tokens, W>,
    input: ProgramletArgument,
    other: Option<ProgramletArgument>,
    vector_values: &'borrow [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &'view mut WorkingStorageView<'working>,
    storage: StorageView<'external>,
    output_binding: usize,
    length: usize,
}

impl<W: VliwWord> ProgramletF32Map for ProgramletF32ArgumentMap<'_, '_, '_, '_, '_, W> {
    fn length(&self) -> usize {
        self.length
    }

    fn input_lane_bits(&mut self, input: usize, lane: usize) -> Result<u32, u32> {
        let argument = match input {
            0 => self.input,
            1 => self.other.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            _ => return Err(ERROR_UNSUPPORTED_VECTOR),
        };
        let value = select_programlet_vector_argument_element(
            &self.tokens,
            argument,
            self.vector_values,
            &*self.working_storage,
            &self.storage,
            None,
            lane,
        )?;
        if value.kind != VALUE_FLOAT32 {
            return Err(ERROR_UNSUPPORTED_VECTOR);
        }
        if value.bits & 0x7f80_0000 == 0x7f80_0000 {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        Ok(value.bits)
    }

    fn write_lane_bits(&mut self, lane: usize, bits: u32) -> Result<(), u32> {
        if lane >= self.length {
            return Err(ERROR_VECTOR_WIDTH);
        }
        self.working_storage
            .write_float32(self.output_binding, lane, bits)
    }
}
/// Apply the **exponential function**, Pyac key `gyik twok`: *"a function in
/// which an independent variable appears as an exponent"*.
pub fn programlet_exponential_f32(value: f32) -> Result<f32, u32> {
    exp_f32(value)
}

/// **exponential function**, Pyac key `gyik twok`: apply its float64 form.
#[cfg(feature = "shader-f64")]
pub fn programlet_exponential_f64(value: f64) -> Result<f64, u32> {
    exp_f64(value)
}
/// `gjat` = magnitude and `bwit` = boundary: the phrase `gjat bwit` is
/// "maximum". The atom names say what the words mean; the local aliases say
/// what this reader does with them.
const MAGNITUDE: u32 = 0xa9b2;
const BOUNDARY: u32 = 0xa831;
pub(super) const MAXIMUM_FIRST: u32 = MAGNITUDE;
pub(super) const MAXIMUM_SECOND: u32 = BOUNDARY;
/// **minimum**, Pyac compound `psec bwit`: *"the smallest possible quantity"*.
pub(super) const MINIMUM_FIRST: u32 = 0xeb44;
pub(super) const MINIMUM_SECOND: u32 = BOUNDARY;

fn vector_precision_matches(vector_kind: u32, scalar_kind: u32) -> bool {
    (vector_kind == VALUE_VECTOR_FLOAT32 && scalar_kind == VALUE_FLOAT32)
        || (vector_kind == VALUE_VECTOR_FLOAT64 && scalar_kind == VALUE_FLOAT64)
}

pub(super) fn apply_f32(
    vector: &ProgramletVectorValue,
    scalar: Option<ProgramletNumber>,
    other: Option<&ProgramletVectorValue>,
    verb: u32,
) -> Result<ProgramletVectorValue, u32> {
    let mut result = *vector;
    let mut result_values = result.values;
    let values = vector.values;
    let scalar_value = match scalar {
        Some(value) => Some(f32::from_bits(value.bits)),
        None => None,
    };
    let mut lane = 0;
    while lane < vector.length {
        let input = f32::from_bits(array_at!(values, lane));
        let other_value = other.map(|value| f32::from_bits(array_at!(value.values, lane)));
        let output = match verb {
            PLUS => input + other_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MAXIMUM_FIRST => other_value
                .map(|other| if other > input { other } else { input })
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MINIMUM_FIRST => other_value
                .map(|other| if other < input { other } else { input })
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MULTIPLY => input * scalar_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            SUBTRACT_VERB => input - scalar_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            DIVIDE_VERB => {
                let divisor = scalar_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                if divisor == 0.0 {
                    return Err(ERROR_DIVISION_BY_ZERO);
                }
                input / divisor
            }
            EXPONENTIAL_VERB => exp_f32(input)?,
            _ => return Err(ERROR_UNSUPPORTED_VECTOR),
        };
        if !is_finite_f32(output) && !(verb == SUBTRACT_VERB && output.to_bits() == 0xff80_0000) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        array_put!(&mut result_values, lane, output.to_bits());
        lane += 1;
    }
    result.values = result_values;
    Ok(result)
}

#[cfg(feature = "shader-f64")]
pub(super) fn apply_f64(
    vector: &ProgramletVectorValue,
    scalar: Option<ProgramletNumber>,
    other: Option<&ProgramletVectorValue>,
    verb: u32,
) -> Result<ProgramletVectorValue, u32> {
    let mut result = *vector;
    let mut result_values = result.values;
    let values = vector.values;
    let scalar_value = match scalar {
        Some(value) => Some(f64::from_bits(
            u64::from(value.bits) | (u64::from(value.high) << 32),
        )),
        None => None,
    };
    let mut lane = 0;
    while lane < vector.length {
        let offset = lane * 2;
        let input = f64::from_bits(
            u64::from(array_at!(values, offset)) | (u64::from(array_at!(values, offset + 1)) << 32),
        );
        let other_value = other.map(|value| {
            f64::from_bits(
                u64::from(array_at!(value.values, offset))
                    | (u64::from(array_at!(value.values, offset + 1)) << 32),
            )
        });
        let output = match verb {
            PLUS => input + other_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MAXIMUM_FIRST => other_value
                .map(|other| if other > input { other } else { input })
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MINIMUM_FIRST => other_value
                .map(|other| if other < input { other } else { input })
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            MULTIPLY => input * scalar_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            SUBTRACT_VERB => input - scalar_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            DIVIDE_VERB => {
                let divisor = scalar_value.ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                if divisor == 0.0 {
                    return Err(ERROR_DIVISION_BY_ZERO);
                }
                input / divisor
            }
            EXPONENTIAL_VERB => programlet_exponential_f64(input)?,
            _ => return Err(ERROR_UNSUPPORTED_VECTOR),
        };
        if !is_finite_f64(output)
            && !(verb == SUBTRACT_VERB && output.to_bits() == 0xfff0_0000_0000_0000)
        {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let bits = output.to_bits();
        array_put!(&mut result_values, offset, bits as u32);
        array_put!(&mut result_values, offset + 1, (bits >> 32) as u32);
        lane += 1;
    }
    result.values = result_values;
    Ok(result)
}

fn reduce_vector(vector: &ProgramletVectorValue, verb: u32) -> Result<ProgramletNumber, u32> {
    if vector.length == 0 {
        return Err(ERROR_VECTOR_WIDTH);
    }
    let values = vector.values;
    if vector.kind == VALUE_VECTOR_FLOAT32 {
        let mut value = f32::from_bits(array_at!(values, 0));
        if verb == MINIMUM_FIRST && !is_finite_f32(value) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut lane = 1;
        while lane < vector.length {
            let next = f32::from_bits(array_at!(values, lane));
            if verb == MINIMUM_FIRST && !is_finite_f32(next) {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            value = if verb == SUM_VERB {
                value + next
            } else if verb == MINIMUM_FIRST && next < value {
                next
            } else if verb != MINIMUM_FIRST && next > value {
                next
            } else {
                value
            };
            lane += 1;
        }
        if !is_finite_f32(value) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        return Ok(ProgramletNumber {
            bits: value.to_bits(),
            high: 0,
            kind: VALUE_FLOAT32,
        });
    }
    #[cfg(feature = "shader-f64")]
    if vector.kind == VALUE_VECTOR_FLOAT64 {
        let bits = u64::from(array_at!(values, 0)) | (u64::from(array_at!(values, 1)) << 32);
        let mut value = f64::from_bits(bits);
        if verb == MINIMUM_FIRST && !is_finite_f64(value) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut lane = 1;
        while lane < vector.length {
            let offset = lane * 2;
            let next = f64::from_bits(
                u64::from(array_at!(values, offset))
                    | (u64::from(array_at!(values, offset + 1)) << 32),
            );
            if verb == MINIMUM_FIRST && !is_finite_f64(next) {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            value = if verb == SUM_VERB {
                value + next
            } else if verb == MINIMUM_FIRST && next < value {
                next
            } else if verb != MINIMUM_FIRST && next > value {
                next
            } else {
                value
            };
            lane += 1;
        }
        if !is_finite_f64(value) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let bits = value.to_bits();
        return Ok(ProgramletNumber {
            bits: bits as u32,
            high: (bits >> 32) as u32,
            kind: VALUE_FLOAT64,
        });
    }
    Err(ERROR_UNSUPPORTED_VECTOR)
}

fn extremum_index(vector: &ProgramletVectorValue, verb: u32) -> Result<u32, u32> {
    if vector.length == 0 {
        return Err(ERROR_VECTOR_WIDTH);
    }
    if vector.kind == VALUE_VECTOR_FLOAT32 {
        let mut extremum = f32::from_bits(array_at!(vector.values, 0));
        if !is_finite_f32(extremum) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut extremum_index = 0;
        let mut lane = 1;
        while lane < vector.length {
            let value = f32::from_bits(array_at!(vector.values, lane));
            if !is_finite_f32(value) {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            if (verb == MINIMUM_FIRST && value < extremum)
                || (verb == MAXIMUM_FIRST && value > extremum)
            {
                extremum = value;
                extremum_index = lane;
            }
            lane += 1;
        }
        return Ok(extremum_index as u32);
    }
    #[cfg(feature = "shader-f64")]
    if vector.kind == VALUE_VECTOR_FLOAT64 {
        let mut extremum = f64::from_bits(
            u64::from(array_at!(vector.values, 0)) | (u64::from(array_at!(vector.values, 1)) << 32),
        );
        if !is_finite_f64(extremum) {
            return Err(ERROR_FLOAT_DOMAIN);
        }
        let mut extremum_index = 0;
        let mut lane = 1;
        while lane < vector.length {
            let offset = lane * 2;
            let value = f64::from_bits(
                u64::from(array_at!(vector.values, offset))
                    | (u64::from(array_at!(vector.values, offset + 1)) << 32),
            );
            if !is_finite_f64(value) {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            if (verb == MINIMUM_FIRST && value < extremum)
                || (verb == MAXIMUM_FIRST && value > extremum)
            {
                extremum = value;
                extremum_index = lane;
            }
            lane += 1;
        }
        return Ok(extremum_index as u32);
    }
    Err(ERROR_UNSUPPORTED_VECTOR)
}

pub(super) fn is_programlet_vector_verb(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    matches!(
        (
            sentence.verb_length,
            sentence_at!(*tokens, sentence.verb_start)
        ),
        (
            1,
            PLUS | MULTIPLY | SUBTRACT_VERB | EXPONENTIAL_VERB | DIVIDE_VERB | SUM_VERB
        ) | (2, MAXIMUM_FIRST | MINIMUM_FIRST)
    )
}

pub(super) fn is_programlet_vector_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    vector_slots: &[ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
) -> bool {
    if !is_programlet_vector_verb(sentence, tokens) {
        return false;
    }
    match sentence.field(SOURCE) {
        Some(source) => {
            programlet_field_is_vector(tokens, source, symbols, arguments, vector_slots)
        }
        None => false,
    }
}

#[inline(never)]
pub(super) fn apply_programlet_vector_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    symbols: &mut [u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    symbol_used: &mut usize,
    arguments: &[ProgramletArgument; MAX_PROGRAMLET_ARGUMENTS],
    frame_index: usize,
    slots: &mut [NumericLocalSlot; MAX_PROGRAMLET_LOCAL_SLOTS],
    vector_slots: &mut [ProgramletVectorSlot; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS],
    vector_values: &mut [u32; MAX_PROGRAMLET_VECTOR_VALUE_WORDS],
    working_storage: &mut WorkingStorageView<'_>,
    storage: &StorageView<'_>,
    mut lane_executor: Option<&mut dyn ProgramletLaneExecutor>,
) -> Result<(), u32> {
    if sentence.mood != DEONTIC || !is_programlet_vector_verb(sentence, tokens) {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let source = sentence.field(SOURCE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    let output = sentence.field(DESTINATION).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
    if sentence.field_count
        != if sentence.field(COMITATIVE).is_some() {
            3
        } else {
            2
        }
    {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    let verb = if sentence.verb_length == 2 {
        let second = sentence_at!(*tokens, sentence.verb_start + 1);
        if second != MAXIMUM_SECOND && second != MINIMUM_SECOND {
            return Err(ERROR_MALFORMED_VECTOR);
        }
        sentence_at!(*tokens, sentence.verb_start)
    } else {
        sentence_at!(*tokens, sentence.verb_start)
    };
    let elementwise_maximum = verb == MAXIMUM_FIRST && sentence.field(COMITATIVE).is_some();
    let elementwise_minimum = verb == MINIMUM_FIRST && sentence.field(COMITATIVE).is_some();
    if elementwise_minimum
        && !programlet_field_is_vector(
            tokens,
            sentence.field(COMITATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
            symbols,
            arguments,
            vector_slots,
        )
    {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    if (verb == MAXIMUM_FIRST && !elementwise_maximum)
        || (verb == MINIMUM_FIRST && !elementwise_minimum)
    {
        let argument = programlet_vector_argument_reference(
            tokens,
            source,
            symbols,
            arguments,
            frame_index,
            vector_slots,
            working_storage,
            storage,
        )?;
        if argument.value_kind == VALUE_VECTOR_FLOAT32
            && argument.vector_length as usize > MAX_VECTOR_LANES
        {
            let mut output_name = NameSpan::EMPTY;
            let mut output_kind = 0;
            let output_error =
                typed_output_name(tokens, output, &mut output_name, &mut output_kind);
            if output_error != 0 {
                return Err(output_error);
            }
            if matches!(output_kind, VALUE_NUMBER | VALUE_FLOAT) {
                let input = ProgramletF32ArgumentInput {
                    tokens: *tokens,
                    argument,
                    vector_values,
                    working_storage,
                    storage: *storage,
                };
                let (extremum_bits, extremum_index) =
                    if let Some(executor) = lane_executor.as_deref_mut() {
                        if verb == MINIMUM_FIRST {
                            executor.minimum_reduce_f32(&input)?
                        } else {
                            executor.maximum_reduce_f32(&input)?
                        }
                    } else {
                        let mut sequential = SequentialProgramletLaneExecutor;
                        if verb == MINIMUM_FIRST {
                            sequential.minimum_reduce_f32(&input)?
                        } else {
                            sequential.maximum_reduce_f32(&input)?
                        }
                    };
                let result = if output_kind == VALUE_NUMBER {
                    ProgramletNumber {
                        bits: extremum_index,
                        high: 0,
                        kind: VALUE_UNSIGNED,
                    }
                } else {
                    ProgramletNumber {
                        bits: extremum_bits,
                        high: 0,
                        kind: VALUE_FLOAT32,
                    }
                };
                write_programlet_scalar(
                    tokens,
                    output,
                    symbols,
                    symbol_used,
                    output_kind,
                    result,
                    slots,
                )?;
                return Ok(());
            }
        }
        #[cfg(feature = "shader-f64")]
        if argument.value_kind == VALUE_VECTOR_FLOAT64
            && argument.vector_length as usize > MAX_VECTOR_LANES
        {
            let mut output_name = NameSpan::EMPTY;
            let mut output_kind = 0;
            let output_error =
                typed_output_name(tokens, output, &mut output_name, &mut output_kind);
            if output_error != 0 {
                return Err(output_error);
            }
            if matches!(output_kind, VALUE_NUMBER | VALUE_FLOAT) {
                let input = ProgramletF64ArgumentInput {
                    tokens: *tokens,
                    argument,
                    vector_values: &*vector_values,
                    working_storage,
                    storage: *storage,
                };
                if input.length() == 0 {
                    return Err(ERROR_VECTOR_WIDTH);
                }
                let (extremum_bits, extremum_index) =
                    if let Some(executor) = lane_executor.as_deref_mut() {
                        if verb == MINIMUM_FIRST {
                            executor.minimum_reduce_f64(&input)?
                        } else {
                            executor.maximum_reduce_f64(&input)?
                        }
                    } else {
                        let mut sequential = SequentialProgramletLaneExecutor;
                        if verb == MINIMUM_FIRST {
                            sequential.minimum_reduce_f64(&input)?
                        } else {
                            sequential.maximum_reduce_f64(&input)?
                        }
                    };
                let result = if output_kind == VALUE_NUMBER {
                    ProgramletNumber {
                        bits: extremum_index,
                        high: 0,
                        kind: VALUE_UNSIGNED,
                    }
                } else {
                    ProgramletNumber {
                        bits: extremum_bits as u32,
                        high: (extremum_bits >> 32) as u32,
                        kind: VALUE_FLOAT64,
                    }
                };
                write_programlet_scalar(
                    tokens,
                    output,
                    symbols,
                    symbol_used,
                    output_kind,
                    result,
                    slots,
                )?;
                return Ok(());
            }
        }
    }
    if verb == SUM_VERB {
        let argument = programlet_vector_argument_reference(
            tokens,
            source,
            symbols,
            arguments,
            frame_index,
            vector_slots,
            working_storage,
            storage,
        )?;
        if argument.value_kind == VALUE_VECTOR_FLOAT32
            && argument.vector_length as usize > MAX_VECTOR_LANES
        {
            if sentence.field(COMITATIVE).is_some() {
                return Err(ERROR_MALFORMED_VECTOR);
            }
            let mut output_name = NameSpan::EMPTY;
            let mut output_kind = 0;
            let output_error =
                typed_output_name(tokens, output, &mut output_name, &mut output_kind);
            if output_error != 0 {
                return Err(output_error);
            }
            if !programlet_type_matches(output_kind, VALUE_FLOAT32) {
                return Err(ERROR_UNSUPPORTED_VECTOR);
            }

            let input = ProgramletF32ArgumentInput {
                tokens: *tokens,
                argument,
                vector_values: &*vector_values,
                working_storage,
                storage: *storage,
            };
            if input.length() == 0 {
                return Err(ERROR_VECTOR_WIDTH);
            }
            let mut sum = f32::from_bits(input.lane_bits(0)?);
            let mut lane = 1;
            while lane < input.length() {
                sum += f32::from_bits(input.lane_bits(lane)?);
                if !is_finite_f32(sum) {
                    return Err(ERROR_FLOAT_DOMAIN);
                }
                lane += 1;
            }
            if !is_finite_f32(sum) {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            write_programlet_scalar(
                tokens,
                output,
                symbols,
                symbol_used,
                output_kind,
                ProgramletNumber {
                    bits: sum.to_bits(),
                    high: 0,
                    kind: VALUE_FLOAT32,
                },
                slots,
            )?;
            return Ok(());
        }
        #[cfg(feature = "shader-f64")]
        if argument.value_kind == VALUE_VECTOR_FLOAT64
            && argument.vector_length as usize > MAX_VECTOR_LANES
        {
            if sentence.field(COMITATIVE).is_some() {
                return Err(ERROR_MALFORMED_VECTOR);
            }
            let mut output_name = NameSpan::EMPTY;
            let mut output_kind = 0;
            let output_error =
                typed_output_name(tokens, output, &mut output_name, &mut output_kind);
            if output_error != 0 {
                return Err(output_error);
            }
            if !programlet_type_matches(output_kind, VALUE_FLOAT64) {
                return Err(ERROR_UNSUPPORTED_VECTOR);
            }

            let input = ProgramletF64ArgumentInput {
                tokens: *tokens,
                argument,
                vector_values: &*vector_values,
                working_storage,
                storage: *storage,
            };
            if input.length() == 0 {
                return Err(ERROR_VECTOR_WIDTH);
            }
            let mut sum = f64::from_bits(input.lane_bits(0)?);
            let mut lane = 1;
            while lane < input.length() {
                sum += f64::from_bits(input.lane_bits(lane)?);
                if !is_finite_f64(sum) {
                    return Err(ERROR_FLOAT_DOMAIN);
                }
                lane += 1;
            }
            if !is_finite_f64(sum) {
                return Err(ERROR_FLOAT_DOMAIN);
            }
            let bits = sum.to_bits();
            write_programlet_scalar(
                tokens,
                output,
                symbols,
                symbol_used,
                output_kind,
                ProgramletNumber {
                    bits: bits as u32,
                    high: (bits >> 32) as u32,
                    kind: VALUE_FLOAT64,
                },
                slots,
            )?;
            return Ok(());
        }
    }
    let wide_operation = match verb {
        PLUS => Some(ProgramletF32Operation::Add),
        MAXIMUM_FIRST => Some(ProgramletF32Operation::Maximum),
        MINIMUM_FIRST => Some(ProgramletF32Operation::Minimum),
        MULTIPLY => Some(ProgramletF32Operation::Multiply),
        SUBTRACT_VERB => Some(ProgramletF32Operation::Subtract),
        DIVIDE_VERB => Some(ProgramletF32Operation::Divide),
        EXPONENTIAL_VERB => Some(ProgramletF32Operation::Exponential),
        _ => None,
    };
    if let Some(operation) = wide_operation {
        let wide_argument = programlet_vector_argument_reference(
            tokens,
            source,
            symbols,
            arguments,
            frame_index,
            vector_slots,
            working_storage,
            storage,
        )?;
        if wide_argument.value_kind == VALUE_VECTOR_FLOAT32
            && wide_argument.vector_length as usize > MAX_VECTOR_LANES
        {
            let length = wide_argument.vector_length as usize;
            if !matches!(
                wide_argument.vector_source_kind,
                VECTOR_SOURCE_QUOTE | VECTOR_SOURCE_STORAGE | VECTOR_SOURCE_WORKING_STORAGE
            ) || (wide_argument.vector_source_kind == VECTOR_SOURCE_STORAGE
                && wide_argument.vector_source_frame != 1)
            {
                return Err(ERROR_UNSUPPORTED_VECTOR);
            }

            let vector_operand = matches!(verb, PLUS | MAXIMUM_FIRST | MINIMUM_FIRST);
            let other_argument = if vector_operand {
                let field = sentence.field(COMITATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
                let argument = programlet_vector_argument_reference(
                    tokens,
                    field,
                    symbols,
                    arguments,
                    frame_index,
                    vector_slots,
                    working_storage,
                    storage,
                )?;
                if argument.value_kind != VALUE_VECTOR_FLOAT32
                    || argument.vector_length as usize != length
                {
                    return Err(if argument.value_kind != VALUE_VECTOR_FLOAT32 {
                        ERROR_UNSUPPORTED_VECTOR
                    } else {
                        ERROR_VECTOR_WIDTH
                    });
                }
                if !matches!(
                    argument.vector_source_kind,
                    VECTOR_SOURCE_QUOTE | VECTOR_SOURCE_STORAGE | VECTOR_SOURCE_WORKING_STORAGE
                ) || (argument.vector_source_kind == VECTOR_SOURCE_STORAGE
                    && argument.vector_source_frame != 1)
                {
                    return Err(ERROR_UNSUPPORTED_VECTOR);
                }
                Some(argument)
            } else {
                None
            };
            let scalar = if vector_operand || verb == EXPONENTIAL_VERB {
                None
            } else {
                Some(read_programlet_float(
                    tokens,
                    sentence.field(COMITATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?,
                    symbols,
                    arguments,
                    slots,
                )?)
            };
            if let Some(scalar) = scalar
                && !vector_precision_matches(VALUE_VECTOR_FLOAT32, scalar.kind)
            {
                return Err(ERROR_UNSUPPORTED_VECTOR);
            }
            if verb == EXPONENTIAL_VERB && sentence.field(COMITATIVE).is_some() {
                return Err(ERROR_MALFORMED_VECTOR);
            }
            let mut output_name = NameSpan::EMPTY;
            let mut output_kind = 0;
            let output_error =
                typed_output_name(tokens, output, &mut output_name, &mut output_kind);
            if output_error != 0 {
                return Err(output_error);
            }
            if !programlet_type_matches(output_kind, VALUE_VECTOR_FLOAT32) {
                return Err(ERROR_UNSUPPORTED_VECTOR);
            }
            let output_slot =
                find_programlet_vector_slot(tokens, output_name, symbols, vector_slots)
                    .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
            let output_slot = array_at!(*vector_slots, output_slot);
            if output_slot.value_kind != VALUE_VECTOR_FLOAT32
                || output_slot.length as usize != length
                || output_slot.storage_binding == 0
            {
                return Err(ERROR_UNSUPPORTED_VECTOR);
            }
            let binding = output_slot.storage_binding as usize - 1;
            let descriptor = *working_storage
                .bindings()
                .get(binding)
                .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
            if descriptor.value_kind != VALUE_VECTOR_FLOAT32 || descriptor.length as usize != length
            {
                return Err(ERROR_MALFORMED_VECTOR);
            }
            if working_storage.read_float32(binding, 0).is_none()
                || working_storage.read_float32(binding, length - 1).is_none()
            {
                return Err(ERROR_MALFORMED_VECTOR);
            }

            let mut lanes = ProgramletF32ArgumentMap {
                tokens: *tokens,
                input: wide_argument,
                other: other_argument,
                vector_values: &*vector_values,
                working_storage,
                storage: *storage,
                output_binding: binding,
                length,
            };
            if let Some(executor) = lane_executor.as_deref_mut() {
                executor.map_wide_f32(&mut lanes, scalar.map(|value| value.bits), operation)?;
            } else {
                let mut sequential = SequentialProgramletLaneExecutor;
                sequential.map_wide_f32(&mut lanes, scalar.map(|value| value.bits), operation)?;
            }
            return Ok(());
        }
    }
    let vector = read_programlet_vector(
        tokens,
        source,
        symbols,
        arguments,
        frame_index,
        vector_slots,
        vector_values,
        working_storage,
        storage,
    )?;
    let extremum_reduction = (verb == MAXIMUM_FIRST && !elementwise_maximum)
        || (verb == MINIMUM_FIRST && !elementwise_minimum);
    if verb == SUM_VERB || extremum_reduction {
        if sentence.field(COMITATIVE).is_some() {
            return Err(ERROR_MALFORMED_VECTOR);
        }
        let mut output_name = NameSpan::EMPTY;
        let mut output_kind = 0;
        let output_error = typed_output_name(tokens, output, &mut output_name, &mut output_kind);
        if output_error != 0 {
            return Err(output_error);
        }
        if extremum_reduction && output_kind == VALUE_NUMBER {
            let index = if vector.kind == VALUE_VECTOR_FLOAT32 && vector.length > 0 {
                if let Some(executor) = lane_executor.as_deref_mut() {
                    if verb == MINIMUM_FIRST {
                        executor
                            .minimum_reduce_f32(&&vector.values[..vector.length])?
                            .1
                    } else {
                        executor
                            .maximum_reduce_f32(&&vector.values[..vector.length])?
                            .1
                    }
                } else {
                    extremum_index(&vector, verb)?
                }
            } else {
                extremum_index(&vector, verb)?
            };
            write_programlet_scalar(
                tokens,
                output,
                symbols,
                symbol_used,
                VALUE_NUMBER,
                ProgramletNumber {
                    bits: index,
                    high: 0,
                    kind: VALUE_UNSIGNED,
                },
                slots,
            )?;
            return Ok(());
        }
        let result = if extremum_reduction
            && vector.kind == VALUE_VECTOR_FLOAT32
            && vector.length > 0
            && let Some(executor) = lane_executor.as_deref_mut()
        {
            let (bits, _) = if verb == MINIMUM_FIRST {
                executor.minimum_reduce_f32(&&vector.values[..vector.length])?
            } else {
                executor.maximum_reduce_f32(&&vector.values[..vector.length])?
            };
            ProgramletNumber {
                bits,
                high: 0,
                kind: VALUE_FLOAT32,
            }
        } else {
            reduce_vector(&vector, verb)?
        };
        write_programlet_scalar(
            tokens,
            output,
            symbols,
            symbol_used,
            output_kind,
            result,
            slots,
        )?;
        return Ok(());
    }
    let other = if matches!(verb, PLUS | MAXIMUM_FIRST | MINIMUM_FIRST) {
        let field = sentence.field(COMITATIVE).ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        Some(read_programlet_vector(
            tokens,
            field,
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
    if let Some(other) = other
        && (other.kind != vector.kind || other.length != vector.length)
    {
        return Err(if other.kind != vector.kind {
            ERROR_UNSUPPORTED_VECTOR
        } else {
            ERROR_VECTOR_WIDTH
        });
    }
    let scalar = if matches!(verb, PLUS | MAXIMUM_FIRST | MINIMUM_FIRST) {
        None
    } else {
        match sentence.field(COMITATIVE) {
            Some(field) => Some(read_programlet_float(
                tokens, field, symbols, arguments, slots,
            )?),
            None => None,
        }
    };
    if !matches!(
        verb,
        EXPONENTIAL_VERB | PLUS | MAXIMUM_FIRST | MINIMUM_FIRST
    ) && scalar.is_none()
    {
        return Err(ERROR_MALFORMED_VECTOR);
    }
    if let Some(value) = scalar
        && !vector_precision_matches(vector.kind, value.kind)
    {
        return Err(ERROR_UNSUPPORTED_VECTOR);
    }
    let result = if vector.kind == VALUE_VECTOR_FLOAT32 {
        let mut worker_result = vector;
        let worker_handled = if vector.length > 0
            && let Some(executor) = lane_executor
        {
            match (verb, other.as_ref(), scalar) {
                (PLUS, Some(other), _) => {
                    executor.add_f32(
                        &vector.values[..vector.length],
                        &other.values[..other.length],
                        &mut worker_result.values[..worker_result.length],
                    )?;
                    true
                }
                (MAXIMUM_FIRST, Some(other), None) => {
                    executor.maximum_f32(
                        &vector.values[..vector.length],
                        &other.values[..other.length],
                        &mut worker_result.values[..worker_result.length],
                    )?;
                    true
                }
                (MINIMUM_FIRST, Some(other), None) => {
                    executor.minimum_f32(
                        &vector.values[..vector.length],
                        &other.values[..other.length],
                        &mut worker_result.values[..worker_result.length],
                    )?;
                    true
                }
                (MULTIPLY, _, Some(scalar)) => {
                    executor.multiply_scalar_f32(
                        &vector.values[..vector.length],
                        scalar.bits,
                        &mut worker_result.values[..worker_result.length],
                    )?;
                    true
                }
                (SUBTRACT_VERB, _, Some(scalar)) => {
                    executor.subtract_scalar_f32(
                        &vector.values[..vector.length],
                        scalar.bits,
                        &mut worker_result.values[..worker_result.length],
                    )?;
                    true
                }
                (DIVIDE_VERB, _, Some(scalar)) => {
                    executor.divide_scalar_f32(
                        &vector.values[..vector.length],
                        scalar.bits,
                        &mut worker_result.values[..worker_result.length],
                    )?;
                    true
                }
                (EXPONENTIAL_VERB, None, None) => {
                    executor.exponential_f32(
                        &vector.values[..vector.length],
                        &mut worker_result.values[..worker_result.length],
                    )?;
                    true
                }
                _ => false,
            }
        } else {
            false
        };
        if worker_handled {
            worker_result
        } else {
            apply_f32(&vector, scalar, other.as_ref(), verb)?
        }
    } else {
        #[cfg(not(feature = "shader-f64"))]
        return Err(ERROR_UNSUPPORTED_VECTOR);
        #[cfg(feature = "shader-f64")]
        {
            let mut worker_result = vector;
            let worker_handled = if vector.length > 0
                && let Some(executor) = lane_executor.as_deref_mut()
            {
                let word_count = vector.length * 2;
                match (verb, other.as_ref(), scalar) {
                    (PLUS, Some(other), _) => {
                        executor.add_f64(
                            &vector.values[..word_count],
                            &other.values[..word_count],
                            &mut worker_result.values[..word_count],
                        )?;
                        true
                    }
                    (MAXIMUM_FIRST, Some(other), None) => {
                        executor.maximum_f64(
                            &vector.values[..word_count],
                            &other.values[..word_count],
                            &mut worker_result.values[..word_count],
                        )?;
                        true
                    }
                    (MINIMUM_FIRST, Some(other), None) => {
                        executor.minimum_f64(
                            &vector.values[..word_count],
                            &other.values[..word_count],
                            &mut worker_result.values[..word_count],
                        )?;
                        true
                    }
                    (MULTIPLY, _, Some(scalar)) => {
                        let bits = u64::from(scalar.bits) | (u64::from(scalar.high) << 32);
                        executor.multiply_scalar_f64(
                            &vector.values[..word_count],
                            bits,
                            &mut worker_result.values[..word_count],
                        )?;
                        true
                    }
                    (SUBTRACT_VERB, _, Some(scalar)) => {
                        let bits = u64::from(scalar.bits) | (u64::from(scalar.high) << 32);
                        executor.subtract_scalar_f64(
                            &vector.values[..word_count],
                            bits,
                            &mut worker_result.values[..word_count],
                        )?;
                        true
                    }
                    (DIVIDE_VERB, _, Some(scalar)) => {
                        let bits = u64::from(scalar.bits) | (u64::from(scalar.high) << 32);
                        executor.divide_scalar_f64(
                            &vector.values[..word_count],
                            bits,
                            &mut worker_result.values[..word_count],
                        )?;
                        true
                    }
                    (EXPONENTIAL_VERB, None, None) => {
                        executor.exponential_f64(
                            &vector.values[..word_count],
                            &mut worker_result.values[..word_count],
                        )?;
                        true
                    }
                    _ => false,
                }
            } else {
                false
            };
            if worker_handled {
                worker_result
            } else {
                apply_f64(&vector, scalar, other.as_ref(), verb)?
            }
        }
    };
    write_programlet_vector(
        tokens,
        output,
        symbols,
        symbol_used,
        result,
        vector_slots,
        vector_values,
        frame_index,
    )?;
    Ok(())
}
