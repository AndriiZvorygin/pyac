use super::*;
use std::vec::Vec;

// Section names in this fixture, each written as the atom it actually is. The
// aliases beside each atom say what the test is using it for, which is the only
// place that intent belongs — an atom does not mean "logits" because a test
// section is called logits.
//
// `psin` = weight, `hzit` = feature, `hgut` = count, `dlek` = vector root
// used as an identifier, `hnap` = answer. Type declarations use `ve`.
const WEIGHT_WORD: u32 = 0x6844;
const FEATURE_WORD: u32 = 0xa8a0;
const COUNT_WORD: u32 = 0xaa90;
const VECTOR_WORD: u32 = 0x2b73;
const ANSWER_WORD: u32 = 0x4930;
const PROJECTION_INPUT_WORD: u32 = 0x4ac6;
const PROJECTION_ROUTINE_NAME: [u32; 2] = [0xeb0b, 0x49b3];
const FLOAT32_VECTOR_GRAMMAR: [u32; 3] = [FLOAT_CLASS, PLURAL_WIDTH, VECTOR_GRAMMAR];

/// The softmax section name is the two-word `weight feature`.
const SOFTMAX_NAME: [u32; 2] = [WEIGHT_WORD, FEATURE_WORD];
const LOGITS_NAME: u32 = FEATURE_WORD;
const ANSWER_NAME: u32 = ANSWER_WORD;
const MAXIMUM_NAME: u32 = COUNT_WORD;
const SHIFTED_NAME: u32 = WEIGHT_WORD;
const EXPONENTIALS_NAME: u32 = VECTOR_WORD;
const SECOND_EXPONENTIALS_NAME: u32 = WEIGHT_WORD;
const DENOMINATOR_NAME: u32 = COUNT_WORD;
const WORD_FORM_NAME: [u32; 2] = [0xa96a, 0x0960]; // `tlat hfam`, word form.
const ANSWER_ROUTINE: u32 = ANSWER_WORD;

fn append_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32], boundaries: &[usize]) {
    for (index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
        let final_codelet = index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
        let mut codelet = [0u32; CODELET_WORDS];
        codelet[0] = u32::from(final_codelet);
        let offset = index * (CODELET_WORDS - 1);
        codelet[1..chunk.len() + 1].copy_from_slice(chunk);
        for (slot, _) in chunk.iter().enumerate() {
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        words.extend(codelet);
    }
}

/// A typed field: the class words lead, then the name. `gi` marks names only,
/// and a class word already identifies the field, so there is exactly one tag.
fn typed_name(kind: &[u32], name: &[u32]) -> std::vec::Vec<u32> {
    let mut field = kind.to_vec();
    field.push(NAME_TYPE);
    field.extend_from_slice(name);
    field
}

/// Append a sentence whose field boundaries are the case words and the mood.
///
/// Deriving them instead of listing them by hand keeps fixtures from drifting
/// when a field gains or loses a word.
fn append_auto(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
    let boundaries: std::vec::Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter(|(_, token)| {
            matches!(
                **token,
                NOMINATIVE
                    | ACCUSATIVE
                    | ESSIVE
                    | DESTINATION
                    | SOURCE
                    | COMITATIVE
                    | INSTRUMENTAL
                    | FROM_INDEX
                    | TO_INDEX
                    | LOCATIVE
                    | SEQUENCE_WAY
                    | GENITIVE_CASE
                    | REALIS
                    | DEONTIC
                    | CONDITIONAL
                    | MOOD_DEFINITION
                    | MOOD_RETURN
                    | MOOD_PARAGRAPH
            )
        })
        .map(|(index, _)| index)
        .collect();
    append_sentence(words, tokens, &boundaries);
}

fn append_softmax_program(words: &mut std::vec::Vec<u32>, mut invocation: std::vec::Vec<u32>) {
    let mut definition = std::vec![NAME_TYPE];
    definition.extend(SOFTMAX_NAME);
    definition.push(NOMINATIVE);
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[LOGITS_NAME]));
    definition.push(SOURCE);
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    definition.push(DESTINATION);
    definition.extend([CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut maximum = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    maximum.extend(typed_name(&[FLOAT_CLASS], &[MAXIMUM_NAME]));
    maximum.push(DESTINATION);
    maximum.extend([0xa9b2, 0xa831, DEONTIC]);
    append_auto(words, &maximum);

    let mut subtract = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    subtract.extend(typed_name(&[], &[MAXIMUM_NAME]));
    subtract.push(COMITATIVE);
    subtract.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[SHIFTED_NAME]));
    subtract.extend([DESTINATION, 0xabd2, DEONTIC]);
    append_auto(words, &subtract);

    let mut exponential = std::vec![NAME_TYPE, SHIFTED_NAME, SOURCE];
    exponential.extend(typed_name(
        &[FLOAT_CLASS, VECTOR_GRAMMAR],
        &[EXPONENTIALS_NAME],
    ));
    exponential.extend([DESTINATION, 0x8c29, DEONTIC]);
    append_auto(words, &exponential);

    let mut sum = std::vec![NAME_TYPE, EXPONENTIALS_NAME, SOURCE];
    sum.extend(typed_name(&[FLOAT_CLASS], &[DENOMINATOR_NAME]));
    sum.extend([DESTINATION, 0xbc8a, DEONTIC]);
    append_auto(words, &sum);

    let mut divide = std::vec![NAME_TYPE, EXPONENTIALS_NAME, SOURCE];
    divide.extend(typed_name(&[], &[DENOMINATOR_NAME]));
    divide.push(COMITATIVE);
    divide.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    divide.extend([DESTINATION, 0x8893, DEONTIC]);
    append_auto(words, &divide);

    let ret = [NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN];
    append_sentence(words, &ret, &[2, 3]);
    let close = [
        NAME_TYPE,
        SOFTMAX_NAME[0],
        SOFTMAX_NAME[1],
        NOMINATIVE,
        CEREMONY,
        MOOD_PARAGRAPH,
    ];
    append_auto(words, &close);

    invocation.push(SOURCE);
    invocation.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    invocation.push(DESTINATION);
    invocation.extend([SOFTMAX_NAME[0], SOFTMAX_NAME[1], DEONTIC]);
    append_auto(words, &invocation);
}

fn append_softmax(words: &mut std::vec::Vec<u32>, logits: &[f32]) {
    let mut quote = std::vec![match logits.len() {
        2 => 0xd11d,
        3 => 0xd71d,
        4 => 0xd21d,
        8 => 0xd31d,
        16 => 0xd41d,
        _ => 0xd61d,
    }];
    if !matches!(logits.len(), 2 | 3 | 4 | 8 | 16) {
        quote.push(logits.len() as u32);
    }
    for value in logits {
        let bits = value.to_bits();
        quote.extend([bits & 0xffff, bits >> 16]);
    }
    append_softmax_program(words, quote);
}

fn append_vector_binary(words: &mut std::vec::Vec<u32>, left: &[f32], right: &[f32], verb: &[u32]) {
    let routine = SOFTMAX_NAME;
    let left_name = LOGITS_NAME;
    let right_name = WEIGHT_WORD;
    let output_name = ANSWER_NAME;
    let mut definition = std::vec![NAME_TYPE, routine[0], routine[1], NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[left_name]));
    definition.push(SOURCE);
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[right_name]));
    definition.push(COMITATIVE);
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[output_name]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut add = std::vec![NAME_TYPE, left_name, SOURCE];
    add.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[right_name]));
    add.push(COMITATIVE);
    add.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[output_name]));
    add.push(DESTINATION);
    add.extend_from_slice(verb);
    add.push(DEONTIC);
    append_auto(words, &add);

    append_auto(words, &[NAME_TYPE, output_name, NOMINATIVE, MOOD_RETURN]);
    append_auto(
        words,
        &[
            NAME_TYPE,
            routine[0],
            routine[1],
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );

    let mut invocation = f32_quote(left);
    invocation.push(SOURCE);
    invocation.extend(f32_quote(right));
    invocation.push(COMITATIVE);
    invocation.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[output_name]));
    invocation.extend([DESTINATION, routine[0], routine[1], DEONTIC]);
    append_auto(words, &invocation);
}

fn append_vector_action(
    words: &mut std::vec::Vec<u32>,
    input: &[f32],
    scalar: Option<f32>,
    verb: u32,
) {
    let routine = SOFTMAX_NAME;
    let mut definition = std::vec![NAME_TYPE, routine[0], routine[1], NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[LOGITS_NAME]));
    definition.push(SOURCE);
    if scalar.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut action = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if let Some(scalar) = scalar {
        action.extend([0xd01d, scalar.to_bits() & 0xffff, scalar.to_bits() >> 16]);
        action.push(COMITATIVE);
    }
    action.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    action.extend([DESTINATION, verb, DEONTIC]);
    append_auto(words, &action);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(
        words,
        &[
            NAME_TYPE,
            routine[0],
            routine[1],
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );

    let mut invocation = f32_quote(input);
    invocation.push(SOURCE);
    if let Some(scalar) = scalar {
        invocation.extend([0xd01d, scalar.to_bits() & 0xffff, scalar.to_bits() >> 16]);
        invocation.push(COMITATIVE);
    }
    invocation.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, routine[0], routine[1], DEONTIC]);
    append_auto(words, &invocation);
}

#[cfg(feature = "shader-f64")]
fn append_f64_vector_operation(
    words: &mut std::vec::Vec<u32>,
    input: &[f64],
    other_vector: Option<&[f64]>,
    scalar: Option<f64>,
    verb: &[u32],
) {
    let mut definition = std::vec![NAME_TYPE, SOFTMAX_NAME[0], SOFTMAX_NAME[1], NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[LOGITS_NAME]));
    definition.push(SOURCE);
    if other_vector.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    } else if scalar.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut action = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if other_vector.is_some() {
        action.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[WEIGHT_WORD]));
        action.push(COMITATIVE);
    } else if let Some(scalar) = scalar {
        let bits = scalar.to_bits();
        action.extend([
            0xd81d,
            bits as u16 as u32,
            (bits >> 16) as u16 as u32,
            (bits >> 32) as u16 as u32,
            (bits >> 48) as u16 as u32,
            COMITATIVE,
        ]);
    }
    action.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    action.extend([DESTINATION, verb[0]]);
    if verb.len() == 2 {
        action.push(verb[1]);
    }
    action.push(DEONTIC);
    append_auto(words, &action);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(
        words,
        &[
            NAME_TYPE,
            SOFTMAX_NAME[0],
            SOFTMAX_NAME[1],
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );

    let mut invocation = f64_quote(input);
    invocation.push(SOURCE);
    if let Some(other) = other_vector {
        invocation.extend(f64_quote(other));
        invocation.push(COMITATIVE);
    } else if let Some(scalar) = scalar {
        let bits = scalar.to_bits();
        invocation.extend([
            0xd81d,
            bits as u16 as u32,
            (bits >> 16) as u16 as u32,
            (bits >> 32) as u16 as u32,
            (bits >> 48) as u16 as u32,
            COMITATIVE,
        ]);
    }
    invocation.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, SOFTMAX_NAME[0], SOFTMAX_NAME[1], DEONTIC]);
    append_auto(words, &invocation);
}

struct CountingLaneExecutor {
    calls: usize,
    lanes: usize,
    wide_calls: usize,
    wide_lanes: usize,
}

impl ProgramletLaneExecutor for CountingLaneExecutor {
    fn map_wide_f32(
        &mut self,
        lanes: &mut dyn ProgramletF32Map,
        scalar: Option<u32>,
        operation: ProgramletF32Operation,
    ) -> Result<(), u32> {
        self.wide_calls += 1;
        self.wide_lanes += lanes.length();
        SequentialProgramletLaneExecutor.map_wide_f32(lanes, scalar, operation)
    }

    fn add_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len();
        SequentialProgramletLaneExecutor.add_f32(left, right, output)
    }

    fn maximum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len();
        SequentialProgramletLaneExecutor.maximum_f32(left, right, output)
    }

    fn minimum_f32(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len();
        SequentialProgramletLaneExecutor.minimum_f32(left, right, output)
    }

    fn maximum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.maximum_reduce_f32(input)
    }

    fn minimum_reduce_f32(&mut self, input: &dyn ProgramletF32Input) -> Result<(u32, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.minimum_reduce_f32(input)
    }

    #[cfg(feature = "shader-f64")]
    fn maximum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.maximum_reduce_f64(input)
    }

    #[cfg(feature = "shader-f64")]
    fn minimum_reduce_f64(&mut self, input: &dyn ProgramletF64Input) -> Result<(u64, u32), u32> {
        self.calls += 1;
        self.lanes += input.length();
        SequentialProgramletLaneExecutor.minimum_reduce_f64(input)
    }

    fn multiply_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.multiply_scalar_f32(input, scalar, output)
    }

    fn subtract_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.subtract_scalar_f32(input, scalar, output)
    }

    fn divide_scalar_f32(
        &mut self,
        input: &[u32],
        scalar: u32,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.divide_scalar_f32(input, scalar, output)
    }

    fn exponential_f32(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len();
        SequentialProgramletLaneExecutor.exponential_f32(input, output)
    }

    #[cfg(feature = "shader-f64")]
    fn add_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len() / 2;
        SequentialProgramletLaneExecutor.add_f64(left, right, output)
    }

    #[cfg(feature = "shader-f64")]
    fn maximum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len() / 2;
        SequentialProgramletLaneExecutor.maximum_f64(left, right, output)
    }

    #[cfg(feature = "shader-f64")]
    fn minimum_f64(&mut self, left: &[u32], right: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += left.len() / 2;
        SequentialProgramletLaneExecutor.minimum_f64(left, right, output)
    }

    #[cfg(feature = "shader-f64")]
    fn multiply_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.multiply_scalar_f64(input, scalar, output)
    }

    #[cfg(feature = "shader-f64")]
    fn subtract_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.subtract_scalar_f64(input, scalar, output)
    }

    #[cfg(feature = "shader-f64")]
    fn divide_scalar_f64(
        &mut self,
        input: &[u32],
        scalar: u64,
        output: &mut [u32],
    ) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.divide_scalar_f64(input, scalar, output)
    }

    #[cfg(feature = "shader-f64")]
    fn exponential_f64(&mut self, input: &[u32], output: &mut [u32]) -> Result<(), u32> {
        self.calls += 1;
        self.lanes += input.len() / 2;
        SequentialProgramletLaneExecutor.exponential_f64(input, output)
    }
}

#[cfg(feature = "shader-f64")]
fn append_softmax_f64(words: &mut std::vec::Vec<u32>, logits: &[f64]) {
    let mut quote = std::vec![match logits.len() {
        2 => 0xd91d,
        3 => 0xdf1d,
        4 => 0xda1d,
        8 => 0xdb1d,
        16 => 0xdc1d,
        _ => 0xde1d,
    }];
    if !matches!(logits.len(), 2 | 3 | 4 | 8 | 16) {
        quote.push(logits.len() as u32);
    }
    for value in logits {
        let bits = value.to_bits();
        quote.extend([
            bits as u32 & 0xffff,
            bits as u32 >> 16,
            (bits >> 32) as u32 & 0xffff,
            (bits >> 48) as u32,
        ]);
    }
    append_softmax_program(words, quote);
}

fn append_argmax_program(words: &mut std::vec::Vec<u32>, quote: std::vec::Vec<u32>) {
    append_maximum_reduction_program(words, quote, NUMBER_TYPE);
}

fn append_maximum_reduction_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
) {
    append_extremum_reduction_program(words, quote, output_type, &[0xa9b2, 0xa831]);
}

fn append_minimum_reduction_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
) {
    append_extremum_reduction_program(words, quote, output_type, &[0xeb44, 0xa831]);
}

fn append_wide_exponential_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    lanes: usize,
) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LOGITS_NAME]));
    definition.push(SOURCE);
    definition.extend(typed_name(&[NUMBER_TYPE], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, EXPONENTIALS_NAME, lanes as u32);
    append_mutable_output_vector(words, SECOND_EXPONENTIALS_NAME, lanes as u32);
    let mut exponential = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    exponential.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[EXPONENTIALS_NAME]));
    exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    append_auto(words, &exponential);

    let mut second_exponential = std::vec![NAME_TYPE, EXPONENTIALS_NAME, SOURCE];
    second_exponential.extend(typed_name(
        &FLOAT32_VECTOR_GRAMMAR,
        &[SECOND_EXPONENTIALS_NAME],
    ));
    second_exponential.extend([DESTINATION, EXPONENTIAL, DEONTIC]);
    append_auto(words, &second_exponential);

    let mut maximum_index = std::vec![NAME_TYPE, SECOND_EXPONENTIALS_NAME, SOURCE];
    maximum_index.extend(typed_name(&[NUMBER_TYPE], &[ANSWER_NAME]));
    maximum_index.extend([DESTINATION, 0xa9b2, 0xa831, DEONTIC]);
    append_auto(words, &maximum_index);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(
        words,
        &[
            NAME_TYPE,
            ANSWER_ROUTINE,
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );

    let mut invocation = quote;
    invocation.push(SOURCE);
    invocation.extend(typed_name(&[NUMBER_TYPE], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

fn append_wide_vector_action_program(
    words: &mut std::vec::Vec<u32>,
    left_quote: std::vec::Vec<u32>,
    right_vector_quote: Option<std::vec::Vec<u32>>,
    scalar: Option<f32>,
    verb: &[u32],
    lanes: usize,
) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LOGITS_NAME]));
    definition.push(SOURCE);
    if right_vector_quote.is_some() {
        definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[WEIGHT_WORD]));
        definition.push(COMITATIVE);
    } else if scalar.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, EXPONENTIALS_NAME, lanes as u32);
    let mut action = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if right_vector_quote.is_some() {
        action.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[WEIGHT_WORD]));
        action.push(COMITATIVE);
    } else if scalar.is_some() {
        action.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        action.push(COMITATIVE);
    }
    action.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[EXPONENTIALS_NAME]));
    action.push(DESTINATION);
    action.extend_from_slice(verb);
    action.push(DEONTIC);
    append_auto(words, &action);
    append_auto(
        words,
        &[NAME_TYPE, EXPONENTIALS_NAME, NOMINATIVE, MOOD_RETURN],
    );
    append_auto(
        words,
        &[
            NAME_TYPE,
            ANSWER_ROUTINE,
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );

    let mut invocation = left_quote;
    invocation.push(SOURCE);
    if let Some(right_quote) = right_vector_quote {
        invocation.extend(right_quote);
        invocation.push(COMITATIVE);
    } else if let Some(value) = scalar {
        let bits = value.to_bits();
        invocation.extend([0xd01d, bits & 0xffff, bits >> 16, COMITATIVE]);
    }
    invocation.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

fn append_extremum_reduction_program(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
    verb: &[u32],
) {
    append_extremum_reduction_program_with_comitative(words, quote, output_type, verb, None);
}

fn append_extremum_reduction_program_with_comitative(
    words: &mut std::vec::Vec<u32>,
    quote: std::vec::Vec<u32>,
    output_type: u32,
    verb: &[u32],
    comitative: Option<f32>,
) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[LOGITS_NAME]));
    definition.push(SOURCE);
    if comitative.is_some() {
        definition.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        definition.push(COMITATIVE);
    }
    definition.extend(typed_name(&[output_type], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut extremum_index = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
    if comitative.is_some() {
        extremum_index.extend(typed_name(&[FLOAT_CLASS], &[COUNT_WORD]));
        extremum_index.push(COMITATIVE);
    }
    extremum_index.extend(typed_name(&[output_type], &[ANSWER_NAME]));
    extremum_index.push(DESTINATION);
    extremum_index.extend_from_slice(verb);
    extremum_index.push(DEONTIC);
    append_auto(words, &extremum_index);

    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    append_auto(
        words,
        &[
            NAME_TYPE,
            ANSWER_ROUTINE,
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );

    let mut invocation = quote;
    invocation.push(SOURCE);
    if let Some(comitative) = comitative {
        let bits = comitative.to_bits();
        invocation.extend([0xd01d, bits & 0xffff, bits >> 16, COMITATIVE]);
    }
    invocation.extend(typed_name(&[output_type], &[ANSWER_NAME]));
    invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

fn f32_quote(values: &[f32]) -> std::vec::Vec<u32> {
    let mut quote = std::vec![match values.len() {
        2 => 0xd11d,
        3 => 0xd71d,
        4 => 0xd21d,
        8 => 0xd31d,
        16 => 0xd41d,
        _ => 0xd61d,
    }];
    if !matches!(values.len(), 2 | 3 | 4 | 8 | 16) {
        quote.push(values.len() as u32);
    }
    for value in values {
        let bits = value.to_bits();
        quote.extend([bits & 0xffff, bits >> 16]);
    }
    quote
}

fn append_mutable_output_vector(words: &mut std::vec::Vec<u32>, name: u32, length: u32) {
    let mut tokens = typed_name(&FLOAT32_VECTOR_GRAMMAR, &[name]);
    tokens.extend([
        NOMINATIVE,
        NUMBER_QUOTE,
        length,
        INSTRUMENTAL,
        VARIABLE,
        REALIS,
    ]);
    append_auto(words, &tokens);
}

fn append_projection_program(words: &mut std::vec::Vec<u32>, width: u32) {
    const INPUT: u32 = PROJECTION_INPUT_WORD;
    const WEIGHTS: u32 = 0x6844;
    let mut definition = std::vec![NAME_TYPE];
    definition.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[INPUT]));
    definition.push(SOURCE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[WEIGHTS]));
    definition.push(INSTRUMENTAL);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, ANSWER_NAME, width);
    let dot = [
        NAME_TYPE,
        INPUT,
        ACCUSATIVE,
        NAME_TYPE,
        ANSWER_NAME,
        DESTINATION,
        THIS_WORD,
        GENITIVE_CASE,
        FROM_INDEX,
        GENITIVE_CASE,
        NUMBER_TYPE,
        LOCATIVE,
        NAME_TYPE,
        WEIGHTS,
        INSTRUMENTAL,
        0x0d62,
        0x8944,
        DEONTIC,
    ];
    append_sentence(words, &dot, &[2, 5, 11, 14, 17]);
    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    let mut close = std::vec![NAME_TYPE];
    close.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    close.extend([NOMINATIVE, CEREMONY, MOOD_PARAGRAPH]);
    append_auto(words, &close);
    let mut invocation = std::vec![
        NAME_TYPE,
        INPUT,
        SOURCE,
        NAME_TYPE,
        WEIGHTS,
        INSTRUMENTAL,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        width,
        TO_INDEX,
        FLOAT_CLASS,
        PLURAL_WIDTH,
        0x2ede,
        NAME_TYPE,
        ANSWER_NAME,
        DESTINATION,
    ];
    invocation.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    invocation.push(DEONTIC);
    append_auto(words, &invocation);
}

fn append_matrix_product_row_program(words: &mut std::vec::Vec<u32>, width: u32, row: u32) {
    const LEFT: u32 = FEATURE_WORD;
    const RIGHT_TRANSPOSED: u32 = WEIGHT_WORD;

    let mut definition = std::vec![NAME_TYPE];
    definition.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    definition.push(NOMINATIVE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LEFT]));
    definition.push(SOURCE);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[RIGHT_TRANSPOSED]));
    definition.push(INSTRUMENTAL);
    definition.extend([NUMBER_QUOTE, 0, SEQUENCE_WAY]);
    definition.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    append_mutable_output_vector(words, ANSWER_NAME, width);
    append_sentence(
        words,
        &[
            NAME_TYPE,
            LEFT,
            ACCUSATIVE,
            NAME_TYPE,
            ANSWER_NAME,
            DESTINATION,
            THIS_WORD,
            GENITIVE_CASE,
            FROM_INDEX,
            GENITIVE_CASE,
            NUMBER_TYPE,
            LOCATIVE,
            NAME_TYPE,
            RIGHT_TRANSPOSED,
            INSTRUMENTAL,
            THIS_WORD,
            GENITIVE_CASE,
            SEQUENCE_WAY,
            GENITIVE_CASE,
            NUMBER_TYPE,
            SEQUENCE_WAY,
            0x0d62,
            0x8944,
            DEONTIC,
        ],
        &[2, 5, 11, 14, 20, 23],
    );
    append_auto(words, &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN]);
    let mut close = std::vec![NAME_TYPE];
    close.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    close.extend([NOMINATIVE, CEREMONY, MOOD_PARAGRAPH]);
    append_auto(words, &close);

    let mut invocation = std::vec![NAME_TYPE, LEFT, SOURCE, NAME_TYPE, RIGHT_TRANSPOSED];
    invocation.extend([
        INSTRUMENTAL,
        NUMBER_QUOTE,
        row,
        SEQUENCE_WAY,
        NUMBER_QUOTE,
        0,
        FROM_INDEX,
        NUMBER_QUOTE,
        width,
        TO_INDEX,
    ]);
    invocation.extend(typed_name(&FLOAT32_VECTOR_GRAMMAR, &[ANSWER_NAME]));
    invocation.push(DESTINATION);
    invocation.extend_from_slice(&PROJECTION_ROUTINE_NAME);
    invocation.push(DEONTIC);
    append_auto(words, &invocation);
}

fn two_matrix_storage(
    left: &[f32],
    left_rows: usize,
    inner: usize,
    right_transposed: &[f32],
    output_columns: usize,
) -> (std::vec::Vec<u32>, std::vec::Vec<u32>, std::vec::Vec<u32>) {
    matrix_storage(
        left,
        left_rows,
        inner,
        right_transposed,
        output_columns,
        inner,
    )
}

fn matrix_storage(
    left: &[f32],
    left_rows: usize,
    left_columns: usize,
    right_transposed: &[f32],
    output_columns: usize,
    right_columns: usize,
) -> (std::vec::Vec<u32>, std::vec::Vec<u32>, std::vec::Vec<u32>) {
    assert_eq!(left.len(), left_rows * left_columns);
    assert_eq!(right_transposed.len(), output_columns * right_columns);
    let mut descriptors = std::vec![2];
    let mut payload = std::vec::Vec::new();
    for (name_index, matrix, rows, columns) in [
        (0u32, left, left_rows, left_columns),
        (1u32, right_transposed, output_columns, right_columns),
    ] {
        let byte_offset = (payload.len() * 4) as u32;
        let byte_length = (matrix.len() * 4) as u32;
        descriptors.extend([
            name_index,
            1,
            byte_offset,
            byte_length,
            4,
            matrix.len() as u32,
            FLOAT_CLASS,
            2,
            rows as u32,
            columns as u32,
        ]);
        descriptors.extend([0; 6]);
        payload.extend(matrix.iter().map(|value| value.to_bits()));
    }
    (descriptors, std::vec![FEATURE_WORD, WEIGHT_WORD], payload)
}

fn execute_matrix_product_program(
    words: &[u32],
    storage: &StorageView<'_>,
) -> (CoreResult, std::vec::Vec<u32>) {
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    let mut payload = std::vec![0; payload_words];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut working_storage = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut payload,
    );
    let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
        words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        storage,
        &mut working_storage,
        &mut symbols,
        &mut frames,
    );
    (result, working_storage.payload_words().to_vec())
}

fn projection_storage(
    width: usize,
) -> (std::vec::Vec<u32>, std::vec::Vec<u32>, std::vec::Vec<u32>) {
    const INPUT: u32 = PROJECTION_INPUT_WORD;
    const WEIGHTS: u32 = 0x6844;
    let mut payload = std::vec::Vec::new();
    for _ in 0..width + width * width {
        payload.push(1.0f32.to_bits());
    }
    let descriptors = [
        2,
        0,
        1,
        0,
        (width * 4) as u32,
        4,
        width as u32,
        FLOAT_CLASS,
        1,
        width as u32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        1,
        1,
        (width * 4) as u32,
        (width * width * 4) as u32,
        4,
        (width * width) as u32,
        FLOAT_CLASS,
        2,
        width as u32,
        width as u32,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    (descriptors.to_vec(), std::vec![INPUT, WEIGHTS], payload)
}

#[cfg(feature = "shader-f64")]
fn f64_quote(values: &[f64]) -> std::vec::Vec<u32> {
    let mut quote = std::vec![match values.len() {
        2 => 0xd91d,
        3 => 0xdf1d,
        4 => 0xda1d,
        8 => 0xdb1d,
        16 => 0xdc1d,
        _ => 0xde1d,
    }];
    if !matches!(values.len(), 2 | 3 | 4 | 8 | 16) {
        quote.push(values.len() as u32);
    }
    for value in values {
        let bits = value.to_bits();
        quote.extend([
            bits as u32 & 0xffff,
            (bits >> 16) as u32 & 0xffff,
            (bits >> 32) as u32 & 0xffff,
            (bits >> 48) as u32,
        ]);
    }
    quote
}

fn run(words: &[u32]) -> CoreResult {
    let codelet_count = words.len() / CODELET_WORDS;
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    execute_numeric_programlet(words, codelet_count, 256, &mut symbols, &mut frames)
}

fn run_with_counting_lane_executor(words: &[u32]) -> (CoreResult, usize, usize) {
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut dependency_executor = SequentialDependencyActionExecutor;
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
        words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        &storage,
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );
    (result, lane_executor.calls, lane_executor.lanes)
}

#[test]
fn scalar_subtraction_signature_does_not_enter_vector_dispatch() {
    let tokens = [
        0xd01d,
        0,
        0x3f80,
        SOURCE,
        0xd01d,
        0,
        0x4000,
        COMITATIVE,
        FLOAT_CLASS,
        NAME_TYPE,
        ANSWER_NAME,
        DESTINATION,
        0xabd2,
        DEONTIC,
    ];
    let mut words = std::vec::Vec::new();
    append_auto(&mut words, &tokens);
    let (token_count, _) = collect_sentence(&words, 1, 0).unwrap();
    let sentence_view = SentenceView::new(&words, 0, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&sentence_view, &mut sentence), 0);
    assert!(!is_programlet_vector_action(
        &sentence,
        &sentence_view,
        &[0; MAX_PROGRAMLET_SYMBOL_WORDS],
        &[ProgramletArgument::EMPTY; MAX_PROGRAMLET_ARGUMENTS],
        &[ProgramletVectorSlot::EMPTY; 8],
    ));
}

#[test]
fn composes_stable_softmax_from_vector_programlet_primitives() {
    let mut words = std::vec::Vec::new();
    append_softmax(&mut words, &[1.0, 2.0, 3.0]);

    let result = run(&words);

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_VECTOR_FLOAT32);
    assert_eq!(result.length, 3);
    let expected = [0.090_030_57_f32, 0.244_728_48, 0.665_240_94];
    for (index, expected) in expected.into_iter().enumerate() {
        let actual = f32::from_bits(result.values[index]);
        assert!((actual - expected).abs() < 1e-6, "lane {index}: {actual}");
    }
    let sum = (0..result.length as usize)
        .map(|index| f32::from_bits(result.values[index]))
        .sum::<f32>();
    assert!((sum - 1.0).abs() < 1e-6);
}

#[test]
fn parallel_vector_add_worker_matches_sequential_programlet_result() {
    let left = [
        1.0, -2.0, 0.5, 8.0, 2.0, 4.0, -3.0, 0.125, 9.0, -5.0, 6.0, 7.0, -8.0, 10.0, 11.0, 12.0,
    ];
    let right = [
        3.0, 4.0, -0.25, 2.0, -2.0, 1.0, 3.0, 0.375, -1.0, 5.0, 2.0, -7.0, 8.0, 10.0, -11.0, 0.5,
    ];
    assert_parallel_vector_binary_action_matches_sequential(&left, &right, &[PLUS]);
}

fn assert_parallel_vector_binary_action_matches_sequential(
    left: &[f32],
    right: &[f32],
    verb: &[u32],
) {
    let mut words = std::vec::Vec::new();
    append_vector_binary(&mut words, left, right, verb);
    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(
        has_programlet_vector_lane_candidate(&words, 0, codelet_count),
        "source and comitative cases should admit a lane worker"
    );
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut dependency_executor = SequentialDependencyActionExecutor;
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
        &words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        &storage,
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );

    assert_eq!(actual.error, 0, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.length, expected.length);
    assert_eq!(
        &actual.values[..actual.length as usize],
        &expected.values[..expected.length as usize]
    );
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, left.len());
}

#[test]
fn parallel_vector_maximum_worker_matches_sequential_case_semantics() {
    let left = [-1.0, 2.0, 0.0, 4.0, -3.0, 5.0, 8.0, -0.5];
    let right = [0.0, 2.0, -0.0, 3.0, -2.0, 5.0, 7.0, 0.5];
    assert_parallel_vector_binary_action_matches_sequential(&left, &right, &[0xa9b2, 0xa831]);
}

#[test]
fn parallel_vector_minimum_worker_matches_sequential_case_semantics() {
    let left = [-1.0, 2.0, 0.0, 4.0, -3.0, 5.0, 8.0, -0.5];
    let right = [0.0, 2.0, -0.0, 3.0, -2.0, 5.0, 7.0, 0.5];
    assert_parallel_vector_binary_action_matches_sequential(&left, &right, &[0xeb44, 0xa831]);
}

fn assert_parallel_vector_action_matches_sequential(
    input: &[f32],
    scalar: Option<f32>,
    verb: u32,
    expected_error: u32,
) {
    let mut words = std::vec::Vec::new();
    append_vector_action(&mut words, input, scalar, verb);
    let expected = run(&words);
    assert_eq!(expected.error, expected_error, "{expected:?}");

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(
        has_programlet_vector_lane_candidate(&words, 0, codelet_count),
        "the source cases should admit a lane worker"
    );
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut dependency_executor = SequentialDependencyActionExecutor;
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
        &words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        &storage,
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );

    assert_eq!(actual.error, expected.error, "{actual:?}");
    if expected.error == 0 {
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.length, expected.length);
        assert_eq!(
            &actual.values[..actual.length as usize],
            &expected.values[..expected.length as usize]
        );
    }
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, input.len());
}

#[test]
fn parallel_vector_scalar_arithmetic_matches_sequential_case_semantics() {
    let input = [1.0, -2.0, 0.5, 8.0, 2.0, 4.0, -3.0, 0.125];
    assert_parallel_vector_action_matches_sequential(&input, Some(2.5), MULTIPLY, 0);
    assert_parallel_vector_action_matches_sequential(&input, Some(2.5), 0xabd2, 0);
    assert_parallel_vector_action_matches_sequential(&input, Some(2.0), 0x8893, 0);
    assert_parallel_vector_action_matches_sequential(
        &input,
        Some(0.0),
        0x8893,
        ERROR_DIVISION_BY_ZERO,
    );
}

#[test]
fn parallel_vector_exponential_worker_matches_sequential_case_semantics() {
    let input = [-2.0, -0.5, 0.0, 1.5, 4.0];
    assert_parallel_vector_action_matches_sequential(&input, None, 0x8c29, 0);
    assert_parallel_vector_action_matches_sequential(&[89.0], None, 0x8c29, ERROR_FLOAT_DOMAIN);
}

#[test]
fn programlet_dot_product_consumes_768_lane_counted_quote_arguments() {
    const LANES: usize = 768;
    let left_values = (1..=LANES)
        .map(|lane| lane as f32)
        .collect::<std::vec::Vec<_>>();
    let right_values = std::vec![2.0f32; LANES];
    let expected = left_values.iter().map(|value| value * 2.0).sum::<f32>();
    let mut tokens = f32_quote(&left_values);
    let left_case = tokens.len();
    tokens.push(ACCUSATIVE);
    tokens.extend(f32_quote(&right_values));
    let right_case = tokens.len();
    tokens.push(INSTRUMENTAL);
    tokens.extend([FLOAT_CLASS, NAME_TYPE, ANSWER_NAME]);
    let destination_case = tokens.len();
    tokens.extend([DESTINATION, 0x0d62, 0x8944, DEONTIC]);
    let mood = tokens.len() - 1;

    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &tokens,
        &[left_case, right_case, destination_case, mood],
    );
    let (token_count, _) = collect_sentence(&words, words.len() / CODELET_WORDS, 0).unwrap();
    let view = SentenceView::new(&words, 0, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);

    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut symbol_used = 0;
    let arguments = [ProgramletArgument::EMPTY; MAX_PROGRAMLET_ARGUMENTS];
    let vector_slots = [ProgramletVectorSlot::EMPTY; MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS];
    let mut vector_values = [0; MAX_PROGRAMLET_VECTOR_VALUE_WORDS];
    let mut slots = [NumericLocalSlot::EMPTY; MAX_PROGRAMLET_LOCAL_SLOTS];
    let mut working_storage = WorkingStorageView::new(&[], &[], &mut []);
    super::super::programlet_vector_composition::apply_programlet_dot_product_store(
        &sentence,
        &view,
        &mut symbols,
        &mut symbol_used,
        &arguments,
        0,
        &mut slots,
        &vector_slots,
        &mut vector_values,
        &mut working_storage,
        &StorageView::EMPTY,
    )
    .expect("wide programlet dot product");

    assert_eq!(f32::from_bits(slots[0].value), expected);
}

#[test]
fn programlet_returns_wide_mutable_output_as_a_named_storage_reference() {
    const WIDTH: usize = 17;
    const OUTPUT: u32 = ANSWER_NAME;

    let mut words = std::vec::Vec::new();
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&[FLOAT_CLASS, VECTOR_GRAMMAR], &[OUTPUT]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(&mut words, &definition);

    append_mutable_output_vector(&mut words, OUTPUT, WIDTH as u32);

    let left = std::vec![3.0f32; WIDTH];
    let right = std::vec![2.0f32; WIDTH];
    let mut dot = f32_quote(&left);
    dot.push(ACCUSATIVE);
    dot.extend(f32_quote(&right));
    dot.extend([
        INSTRUMENTAL,
        NAME_TYPE,
        OUTPUT,
        DESTINATION,
        NUMBER_QUOTE,
        16,
        LOCATIVE,
    ]);
    dot.extend([0x0d62, 0x8944, DEONTIC]);
    append_auto(&mut words, &dot);
    append_auto(&mut words, &[NAME_TYPE, OUTPUT, NOMINATIVE, MOOD_RETURN]);
    append_auto(
        &mut words,
        &[
            NAME_TYPE,
            ANSWER_ROUTINE,
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );
    append_auto(
        &mut words,
        &[
            FLOAT_CLASS,
            VECTOR_GRAMMAR,
            NAME_TYPE,
            OUTPUT,
            DESTINATION,
            ANSWER_ROUTINE,
            DEONTIC,
        ],
    );

    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    assert_eq!(binding_count, 1);
    assert_eq!(name_count, 1);
    assert_eq!(payload_words, WIDTH);

    let mut payload = [0; WIDTH];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let result = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut payload[..payload_words],
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                256,
                &directory,
                0,
                &StorageView::EMPTY,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        assert_eq!(working.read_float32(0, 16), Some(102.0f32.to_bits()));
        result
    };

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_STORAGE_REFERENCE);
    assert_eq!(result.length, 1);
    assert_eq!(result.values[0], 0);
    assert_eq!(result.values[1], WIDTH as u32);
}

#[test]
fn programlet_loop_writes_each_wide_storage_matrix_projection_row() {
    const WIDTH: usize = 17;
    let mut words = std::vec::Vec::new();
    append_projection_program(&mut words, WIDTH as u32);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let (storage_descriptors, storage_names, storage_payload) = projection_storage(WIDTH);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);
    assert_eq!(storage.section_count(), 2);
    assert_eq!(storage.name_word(0), Some(PROJECTION_INPUT_WORD));
    assert_eq!(storage.name_word(1), Some(0x6844));
    assert_eq!(storage.descriptor(1, 5), Some((WIDTH * WIDTH) as u32));
    assert_eq!(storage.shape(1, 0), Some(WIDTH as u32));
    assert_eq!(storage.shape(1, 1), Some(WIDTH as u32));
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    let mut payload = std::vec![0; payload_words];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let result = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut payload,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        assert_eq!(
            result.error,
            0,
            "{result:?}; frame={:?}; args={:?}; vectors={:?}",
            frames.controls[0],
            &frames.arguments[..MAX_PROGRAMLET_ARGUMENTS],
            &frames.vector_slots[..MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS]
        );
        assert_eq!(
            working.payload_words(),
            std::vec![(WIDTH as f32).to_bits(); WIDTH]
        );
        result
    };

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_STORAGE_REFERENCE);
    assert_eq!(result.values[1], WIDTH as u32);
}

#[test]
fn rowwise_matrix_product_selects_a_left_row_and_transposed_right_rows() {
    const ROWS: usize = 2;
    const INNER: usize = 3;
    const COLUMNS: usize = 768;
    let left = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let right_transposed = (0..COLUMNS)
        .flat_map(|column| [column as f32 + 1.0, 1.0, 1.0])
        .collect::<std::vec::Vec<_>>();
    let (storage_descriptors, storage_names, storage_payload) =
        two_matrix_storage(&left, ROWS, INNER, &right_transposed, COLUMNS);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);

    let mut words = std::vec::Vec::new();
    append_matrix_product_row_program(&mut words, COLUMNS as u32, 1);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    assert_eq!(payload_words, COLUMNS);

    let mut planning_payload = std::vec![0; payload_words];
    let planning_working = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut planning_payload,
    );
    assert_eq!(
        plan_parallel_programlet_loop(
            &words,
            0,
            codelet_count,
            &directory,
            0,
            &storage,
            &planning_working,
        ),
        Ok(Some(ProgramletLoopPlan {
            start_index: 0,
            end_index: COLUMNS as u32,
            output_width: COLUMNS as u32,
        }))
    );

    let mut output = std::vec![0; payload_words];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let (result, actual) = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut output,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        (result, working.payload_words().to_vec())
    };

    assert_eq!(
        result.error,
        0,
        "{result:?}; frame={:?}; arguments={:?}",
        frames.controls[0],
        &frames.arguments[..MAX_PROGRAMLET_ARGUMENTS]
    );
    assert_eq!(result.value_kind, VALUE_STORAGE_REFERENCE);
    assert_eq!(result.values[1], COLUMNS as u32);
    let expected = (0..COLUMNS)
        .map(|column| (4.0 * (column as f32 + 1.0) + 5.0 + 6.0).to_bits())
        .collect::<std::vec::Vec<_>>();
    assert_eq!(actual, expected);

    let mut isolated = std::vec![0; payload_words];
    for column in 0..COLUMNS as u32 {
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut isolated,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
                column,
            );
        assert_eq!(result.error, 0, "column {column}: {result:?}");
    }
    assert_eq!(isolated, actual);
}

#[test]
fn rowwise_matrix_product_rejects_mismatched_inner_dimensions() {
    const ROWS: usize = 2;
    const COLUMNS: usize = 5;
    let left = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let right_transposed = [0.5; COLUMNS * 4];
    let (descriptors, names, payload) =
        matrix_storage(&left, ROWS, 3, &right_transposed, COLUMNS, 4);
    let storage = StorageView::new(&descriptors, &names, &payload);
    let mut words = std::vec::Vec::new();
    append_matrix_product_row_program(&mut words, COLUMNS as u32, 0);

    let (result, _) = execute_matrix_product_program(&words, &storage);
    assert_eq!(result.error, ERROR_VECTOR_WIDTH);
}

#[test]
fn rowwise_matrix_product_rejects_a_left_row_outside_the_declared_shape() {
    const ROWS: usize = 2;
    const INNER: usize = 3;
    const COLUMNS: usize = 5;
    let left = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
    let right_transposed = [0.5; COLUMNS * INNER];
    let (descriptors, names, payload) =
        two_matrix_storage(&left, ROWS, INNER, &right_transposed, COLUMNS);
    let storage = StorageView::new(&descriptors, &names, &payload);
    let mut words = std::vec::Vec::new();
    append_matrix_product_row_program(&mut words, COLUMNS as u32, ROWS as u32);

    let (result, _) = execute_matrix_product_program(&words, &storage);
    assert_eq!(result.error, ERROR_VECTOR_WIDTH);
}

#[test]
fn isolated_projection_loop_iterations_match_the_sequential_loop_result() {
    const WIDTH: usize = 17;
    let mut words = std::vec::Vec::new();
    append_projection_program(&mut words, WIDTH as u32);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let (storage_descriptors, storage_names, storage_payload) = projection_storage(WIDTH);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");

    let mut planning_payload = std::vec![0; payload_words];
    let planning_view = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut planning_payload,
    );
    assert_eq!(
        plan_parallel_programlet_loop(
            &words,
            0,
            codelet_count,
            &directory,
            0,
            &storage,
            &planning_view,
        ),
        Ok(Some(ProgramletLoopPlan {
            start_index: 0,
            end_index: WIDTH as u32,
            output_width: WIDTH as u32,
        }))
    );

    let mut sequential_payload = std::vec![0; payload_words];
    {
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut sequential_payload,
        );
        let result =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut working,
                &mut symbols,
                &mut frames,
            );
        assert_eq!(result.error, 0, "{result:?}");
    }

    let mut split_payload = std::vec![0; payload_words];
    for loop_iteration in 0..WIDTH as u32 {
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut split_payload,
        );
        let result = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &storage,
            &mut working,
            &mut symbols,
            &mut frames,
            loop_iteration,
        );
        assert_eq!(result.error, 0, "iteration {loop_iteration}: {result:?}");
    }

    assert_eq!(split_payload, sequential_payload);
}

#[test]
fn parallel_projection_plan_rejects_a_read_that_aliases_its_output() {
    const WIDTH: usize = 17;
    let mut words = std::vec::Vec::new();
    append_projection_program(&mut words, WIDTH as u32);
    let codelet_count = words.len() / CODELET_WORDS;

    let mut cursor = 0;
    let mut replaced = false;
    while cursor < codelet_count {
        let (token_count, next_codelet) =
            collect_sentence_at(&words, codelet_count, 0, codelet_count, cursor)
                .expect("well-formed fixture sentence");
        let view = SentenceView::new(&words, cursor, token_count);
        let mut sentence = ParsedSentence::empty();
        assert_eq!(parse_sentence(&view, &mut sentence), 0);
        if is_programlet_dot_product_store(&sentence, &view) {
            let input = sentence.field(ACCUSATIVE).expect("dot input");
            let word_index = view.word_index(input.start);
            words[word_index] = ANSWER_NAME;
            replaced = true;
            break;
        }
        cursor = next_codelet;
    }
    assert!(replaced, "projection action was found");

    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let (storage_descriptors, storage_names, storage_payload) = projection_storage(WIDTH);
    let storage = StorageView::new(&storage_descriptors, &storage_names, &storage_payload);
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working storage layout");
    let mut payload = std::vec![0; payload_words];
    let working = WorkingStorageView::new(
        &bindings[..binding_count],
        &names[..name_count],
        &mut payload,
    );

    assert_eq!(
        plan_parallel_programlet_loop(&words, 0, codelet_count, &directory, 0, &storage, &working,),
        Ok(None),
        "an input/output alias must use sequential execution"
    );
}

#[test]
fn vector_call_argument_keeps_a_pointer_into_the_original_packet() {
    let mut words = std::vec::Vec::new();
    append_softmax(&mut words, &[1.0, 2.0, 3.0]);
    let codelet_count = words.len() / CODELET_WORDS;
    let invocation_start = last_programlet_sentence_start(&words, 0, codelet_count).unwrap();
    let (invocation_length, _) = collect_sentence(&words, codelet_count, invocation_start).unwrap();
    let invocation_view = SentenceView::new(&words, invocation_start, invocation_length);
    let mut invocation = ParsedSentence::empty();
    assert_eq!(parse_sentence(&invocation_view, &mut invocation), 0);
    let source = invocation.field(SOURCE).unwrap();
    let expected_word_index = invocation_view.word_index(source.start);

    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let result = execute_numeric_programlet(&words, codelet_count, 256, &mut symbols, &mut frames);

    assert_eq!(result.error, 0, "{result:?}");
    let argument = frames.arguments[0];
    assert_eq!(argument.vector_source_kind, VECTOR_SOURCE_QUOTE);
    assert_eq!(argument.vector_source_index as usize, expected_word_index);
    assert_eq!(argument.vector_source_length as usize, source.length);
    assert_eq!(argument.vector_length, 3);
}

#[test]
fn stable_softmax_handles_equal_logits_and_rejects_empty_vectors() {
    let mut equal_words = std::vec::Vec::new();
    append_softmax(&mut equal_words, &[0.0, 0.0, 0.0]);
    let equal = run(&equal_words);
    assert_eq!(equal.error, 0, "{equal:?}");
    for index in 0..3 {
        assert!((f32::from_bits(equal.values[index]) - 1.0 / 3.0).abs() < 1e-6);
    }

    let mut extreme_words = std::vec::Vec::new();
    append_softmax(&mut extreme_words, &[f32::MAX, -f32::MAX]);
    let extreme = run(&extreme_words);
    assert_eq!(extreme.error, 0, "{extreme:?}");
    assert_eq!(f32::from_bits(extreme.values[0]), 1.0);
    assert_eq!(f32::from_bits(extreme.values[1]), 0.0);

    let mut empty_words = std::vec::Vec::new();
    append_softmax(&mut empty_words, &[]);
    let empty = run(&empty_words);
    assert_ne!(empty.error, 0);
}

#[test]
fn maximum_with_unsigned_output_returns_the_first_maximum_index() {
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f32_quote(&[1.0, 2.0, 2.0, 0.0]));
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 1);

    let mut last_lane_words = std::vec::Vec::new();
    append_argmax_program(
        &mut last_lane_words,
        f32_quote(&[
            0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
        ]),
    );
    let last_lane = run(&last_lane_words);
    assert_eq!(last_lane.error, 0, "{last_lane:?}");
    assert_eq!(last_lane.value_kind, VALUE_UNSIGNED);
    assert_eq!(last_lane.values[0], 15);

    let mut empty_words = std::vec::Vec::new();
    append_argmax_program(&mut empty_words, f32_quote(&[]));
    assert_eq!(run(&empty_words).error, ERROR_VECTOR_WIDTH);
}

#[test]
fn minimum_with_unsigned_output_returns_the_first_minimum_index() {
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&[3.0, -2.0, -2.0, 0.0]), NUMBER_TYPE);
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 1);
}

#[test]
fn minimum_with_float_output_returns_the_minimum_value() {
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&[3.0, -2.0, -2.0, 0.0]), FLOAT_CLASS);
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_FLOAT32);
    assert_eq!(f32::from_bits(result.values[0]), -2.0);
}

#[test]
fn minimum_reduction_program_is_a_parallel_lane_candidate() {
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&[3.0, -2.0, -2.0, 0.0]), NUMBER_TYPE);
    assert!(has_programlet_vector_lane_candidate(
        &words,
        0,
        words.len() / CODELET_WORDS
    ));
}

#[test]
fn minimum_reduction_rejects_a_comitative_operand() {
    let mut words = std::vec::Vec::new();
    append_extremum_reduction_program_with_comitative(
        &mut words,
        f32_quote(&[1.0, -1.0]),
        FLOAT_CLASS,
        &[0xeb44, 0xa831],
        Some(1.0),
    );

    assert_eq!(run(&words).error, ERROR_MALFORMED);
}

#[test]
fn parallel_minimum_worker_matches_sequential_first_tie_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![1.0f32; 128];
    values[63] = -100.0;
    values[64] = -100.0;
    append_minimum_reduction_program(&mut words, f32_quote(&values), NUMBER_TYPE);

    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_UNSIGNED);
    assert_eq!(expected.values[0], 63);

    let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(calls, 1);
    assert_eq!(lanes, 128);
}

#[test]
fn parallel_minimum_value_worker_matches_sequential_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![1.0f32; 128];
    values[63] = -100.0;
    values[64] = -100.0;
    append_minimum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS);

    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_FLOAT32);
    assert_eq!(f32::from_bits(expected.values[0]), -100.0);

    let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(calls, 1);
    assert_eq!(lanes, 128);
}

#[test]
fn parallel_minimum_preserves_the_first_signed_zero_tie() {
    for values in [[0.0f32, -0.0], [-0.0, 0.0]] {
        let mut words = std::vec::Vec::new();
        append_minimum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS);
        let expected = run(&words);
        assert_eq!(expected.error, 0, "{expected:?}");
        let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
        assert_eq!(actual.error, expected.error, "{actual:?}");
        assert_eq!(actual.values[0], expected.values[0]);
        assert_eq!(actual.values[0], values[0].to_bits());
        assert_eq!(calls, 1);
        assert_eq!(lanes, 2);
    }
}

#[test]
fn counted_minimum_quote_accepts_the_full_u16_lane_count() {
    let mut values = std::vec![1.0f32; MAX_U16 as usize];
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f32_quote(&values), NUMBER_TYPE);

    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}

#[test]
fn counted_storage_vectors_support_maximum_and_minimum_reductions() {
    const LANES: usize = MAX_U16 as usize;
    let mut values = std::vec![1.0f32; LANES];
    values[65_533] = 100.0;
    values[65_534] = 100.0;
    let payload = values
        .iter()
        .map(|value| value.to_bits())
        .collect::<std::vec::Vec<_>>();
    let descriptors = [
        1,
        0,
        1,
        0,
        (LANES * 4) as u32,
        4,
        LANES as u32,
        FLOAT_CLASS,
        1,
        LANES as u32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let storage_names = [LOGITS_NAME];
    let storage = StorageView::new(&descriptors, &storage_names, &payload);

    for (verb, output_type, expected_kind, expected_value) in [
        (&[0xa9b2, 0xa831][..], NUMBER_TYPE, VALUE_UNSIGNED, 65_533),
        (
            &[0xeb44, 0xa831][..],
            FLOAT_CLASS,
            VALUE_FLOAT32,
            1.0f32.to_bits(),
        ),
    ] {
        let mut words = std::vec::Vec::new();
        append_extremum_reduction_program(
            &mut words,
            typed_name(&FLOAT32_VECTOR_GRAMMAR, &[LOGITS_NAME]),
            output_type,
            verb,
        );
        let codelet_count = words.len() / CODELET_WORDS;
        let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
        build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
            .expect("routine directory");

        let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut sequential_frames = ProgramletStack::EMPTY;
        let mut sequential_payload = [];
        let mut sequential_working = WorkingStorageView::new(&[], &[], &mut sequential_payload);
        let expected =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut sequential_working,
                &mut sequential_symbols,
                &mut sequential_frames,
            );
        assert_eq!(
            expected.error, 0,
            "sequential storage reduction: {expected:?}"
        );
        assert_eq!(expected.value_kind, expected_kind);
        assert_eq!(expected.values[0], expected_value);

        let mut parallel_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut parallel_frames = ProgramletStack::EMPTY;
        let mut parallel_scratch = DependencyExecutionScratch::EMPTY;
        let mut parallel_payload = [];
        let mut parallel_working = WorkingStorageView::new(&[], &[], &mut parallel_payload);
        let mut dependency_executor = SequentialDependencyActionExecutor;
        let mut lane_executor = CountingLaneExecutor {
            calls: 0,
            lanes: 0,
            wide_calls: 0,
            wide_lanes: 0,
        };
        let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &storage,
            &mut parallel_working,
            &mut parallel_symbols,
            &mut parallel_frames,
            &mut parallel_scratch,
            &mut dependency_executor,
            &mut lane_executor,
        );
        assert_eq!(actual.error, expected.error, "lane worker: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values[0], expected.values[0]);
        assert_eq!(lane_executor.calls, 1);
        assert_eq!(lane_executor.lanes, LANES);
    }
}

#[test]
fn counted_working_storage_vectors_support_maximum_and_minimum_reductions() {
    const LANES: usize = MAX_U16 as usize;
    for (verb, output_type, expected_kind, expected_value) in [
        (&[0xa9b2, 0xa831][..], NUMBER_TYPE, VALUE_UNSIGNED, 0),
        (
            &[0xeb44, 0xa831][..],
            FLOAT_CLASS,
            VALUE_FLOAT32,
            0.0f32.to_bits(),
        ),
    ] {
        let mut words = std::vec::Vec::new();
        let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
        definition.extend(typed_name(&[output_type], &[ANSWER_NAME]));
        definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
        append_auto(&mut words, &definition);
        append_mutable_output_vector(&mut words, LOGITS_NAME, LANES as u32);
        let mut extremum = std::vec![NAME_TYPE, LOGITS_NAME, SOURCE];
        extremum.extend(typed_name(&[output_type], &[ANSWER_NAME]));
        extremum.extend([DESTINATION, verb[0], verb[1], DEONTIC]);
        append_auto(&mut words, &extremum);
        append_auto(
            &mut words,
            &[NAME_TYPE, ANSWER_NAME, NOMINATIVE, MOOD_RETURN],
        );
        append_auto(
            &mut words,
            &[
                NAME_TYPE,
                ANSWER_ROUTINE,
                NOMINATIVE,
                CEREMONY,
                MOOD_PARAGRAPH,
            ],
        );
        let mut invocation = typed_name(&[output_type], &[ANSWER_NAME]);
        invocation.extend([DESTINATION, ANSWER_ROUTINE, DEONTIC]);
        append_auto(&mut words, &invocation);
        let codelet_count = words.len() / CODELET_WORDS;
        let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
        build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
            .expect("routine directory");
        let mut bindings = [WorkingStorageBinding::EMPTY; 1];
        let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let (binding_count, name_count, payload_words) = discover_programlet_working_storage(
            &words,
            0,
            codelet_count,
            &mut bindings,
            &mut names,
        )
        .expect("working-storage declaration");
        assert_eq!(payload_words, LANES);

        let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut sequential_frames = ProgramletStack::EMPTY;
        let mut sequential_payload = std::vec![0; payload_words];
        let mut sequential_working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut sequential_payload,
        );
        let expected =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &StorageView::EMPTY,
                &mut sequential_working,
                &mut sequential_symbols,
                &mut sequential_frames,
            );
        assert_eq!(expected.error, 0, "sequential working vector: {expected:?}");
        assert_eq!(expected.value_kind, expected_kind);
        assert_eq!(expected.values[0], expected_value);

        let mut parallel_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut parallel_frames = ProgramletStack::EMPTY;
        let mut parallel_scratch = DependencyExecutionScratch::EMPTY;
        let mut parallel_payload = std::vec![0; payload_words];
        let mut parallel_working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut parallel_payload,
        );
        let mut dependency_executor = SequentialDependencyActionExecutor;
        let mut lane_executor = CountingLaneExecutor {
            calls: 0,
            lanes: 0,
            wide_calls: 0,
            wide_lanes: 0,
        };
        let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut parallel_working,
            &mut parallel_symbols,
            &mut parallel_frames,
            &mut parallel_scratch,
            &mut dependency_executor,
            &mut lane_executor,
        );
        assert_eq!(actual.error, expected.error, "lane worker: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values[0], expected.values[0]);
        assert_eq!(lane_executor.calls, 1);
        assert_eq!(lane_executor.lanes, LANES);
    }
}

#[test]
fn counted_quote_sum_supports_full_width_sequentially() {
    const LANES: usize = MAX_U16 as usize;
    let values = (0..LANES)
        .map(|lane| (lane % 4) as f32 / 4.0 - 0.25)
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    append_extremum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS, &[0xbc8a]);

    let result = run(&words);
    let expected = values
        .iter()
        .copied()
        .skip(1)
        .fold(values[0], |sum, value| sum + value);
    assert_eq!(result.error, 0, "wide sequential sum: {result:?}");
    assert_eq!(result.value_kind, VALUE_FLOAT32);
    assert_eq!(result.values[0], expected.to_bits());
    assert_eq!(expected, 8191.5);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_sum_supports_full_width_sequentially() {
    const LANES: usize = MAX_U16 as usize;
    let values = (0..LANES)
        .map(|lane| (lane % 4) as f64 / 4.0 - 0.25)
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    append_extremum_reduction_program(&mut words, f64_quote(&values), FLOAT_CLASS, &[0xbc8a]);

    let result = run(&words);
    let expected = values
        .iter()
        .copied()
        .skip(1)
        .fold(values[0], |sum, value| sum + value);
    assert_eq!(result.error, 0, "wide float64 sequential sum: {result:?}");
    assert_eq!(result.value_kind, VALUE_FLOAT64);
    let actual = f64::from_bits(u64::from(result.values[0]) | (u64::from(result.values[1]) << 32));
    assert_eq!(actual, expected);
    assert_eq!(expected, 8191.5);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_argmax_supports_full_width_and_first_tie() {
    let mut values = std::vec![-1.0f64; MAX_U16 as usize];
    values[65_533] = 100.0;
    values[65_534] = 100.0;
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f64_quote(&values));

    let result = run(&words);
    let (worker_result, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(result.error, 0, "wide float64 argmax: {result:?}");
    assert_eq!(worker_result, result);
    assert_eq!(calls, 1);
    assert_eq!(lanes, MAX_U16 as usize);
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_argmin_supports_full_width_and_first_tie() {
    let mut values = std::vec![1.0f64; MAX_U16 as usize];
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f64_quote(&values), NUMBER_TYPE);

    let result = run(&words);
    let (worker_result, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(result.error, 0, "wide float64 argmin: {result:?}");
    assert_eq!(worker_result, result);
    assert_eq!(calls, 1);
    assert_eq!(lanes, MAX_U16 as usize);
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_float64_quote_minimum_value_supports_full_width() {
    let mut values = (0..MAX_U16 as usize)
        .map(|lane| (lane % 13) as f64)
        .collect::<std::vec::Vec<_>>();
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let mut words = std::vec::Vec::new();
    append_minimum_reduction_program(&mut words, f64_quote(&values), FLOAT_CLASS);

    let result = run(&words);
    let (worker_result, calls, lanes) = run_with_counting_lane_executor(&words);
    assert_eq!(result.error, 0, "wide float64 minimum: {result:?}");
    assert_eq!(worker_result, result);
    assert_eq!(calls, 1);
    assert_eq!(lanes, MAX_U16 as usize);
    assert_eq!(result.value_kind, VALUE_FLOAT64);
    let actual = f64::from_bits(u64::from(result.values[0]) | (u64::from(result.values[1]) << 32));
    assert_eq!(actual, -100.0);
}

#[test]
#[cfg(feature = "shader-f64")]
fn counted_external_float64_storage_supports_minimum_value_and_first_argmin() {
    const LANES: usize = MAX_U16 as usize;
    let mut values = std::vec![1.0f64; LANES];
    values[65_533] = -100.0;
    values[65_534] = -100.0;
    let payload = values
        .iter()
        .flat_map(|value| {
            let bits = value.to_bits();
            [bits as u32, (bits >> 32) as u32]
        })
        .collect::<std::vec::Vec<_>>();
    let descriptors = [
        1,
        0,
        1,
        0,
        (LANES * 8) as u32,
        8,
        LANES as u32,
        FLOAT_CLASS,
        1,
        LANES as u32,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ];
    let storage_names = [LOGITS_NAME];
    let storage = StorageView::new(&descriptors, &storage_names, &payload);

    for (output_type, expected_kind, expected_value) in [
        (NUMBER_TYPE, VALUE_UNSIGNED, 65_533),
        (FLOAT_CLASS, VALUE_FLOAT64, (-100.0f64).to_bits() as u32),
    ] {
        let mut words = std::vec::Vec::new();
        let input_type = [FLOAT_CLASS, 0x6b57, VECTOR_GRAMMAR];
        append_extremum_reduction_program(
            &mut words,
            typed_name(&input_type, &[LOGITS_NAME]),
            output_type,
            &[0xeb44, 0xa831],
        );
        let codelet_count = words.len() / CODELET_WORDS;
        let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
        build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
            .expect("routine directory");

        let mut sequential_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut sequential_frames = ProgramletStack::EMPTY;
        let mut sequential_payload = [];
        let mut sequential_working = WorkingStorageView::new(&[], &[], &mut sequential_payload);
        let expected =
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &storage,
                &mut sequential_working,
                &mut sequential_symbols,
                &mut sequential_frames,
            );
        assert_eq!(expected.error, 0, "sequential f64 storage: {expected:?}");
        assert_eq!(expected.value_kind, expected_kind);
        if expected_kind == VALUE_FLOAT64 {
            assert_eq!(expected.values[0], expected_value);
            assert_eq!(expected.values[1], (values[65_533].to_bits() >> 32) as u32);
        } else {
            assert_eq!(expected.values[0], expected_value);
        }

        let mut parallel_symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut parallel_frames = ProgramletStack::EMPTY;
        let mut parallel_scratch = DependencyExecutionScratch::EMPTY;
        let mut parallel_payload = [];
        let mut parallel_working = WorkingStorageView::new(&[], &[], &mut parallel_payload);
        let mut dependency_executor = SequentialDependencyActionExecutor;
        let mut lane_executor = CountingLaneExecutor {
            calls: 0,
            lanes: 0,
            wide_calls: 0,
            wide_lanes: 0,
        };
        let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &storage,
            &mut parallel_working,
            &mut parallel_symbols,
            &mut parallel_frames,
            &mut parallel_scratch,
            &mut dependency_executor,
            &mut lane_executor,
        );
        assert_eq!(actual.error, expected.error, "lane worker: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values, expected.values);
        assert_eq!(lane_executor.calls, 1);
        assert_eq!(lane_executor.lanes, LANES);
    }
}

#[test]
fn counted_quote_exponential_maps_to_working_storage_at_full_width() {
    const LANES: usize = MAX_U16 as usize;
    let values = (0..LANES)
        .map(|index| if index + 1 == LANES { 0.0 } else { -1.0 })
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    append_wide_exponential_program(&mut words, f32_quote(&values), LANES);
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 2];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working-storage declaration");
    assert_eq!(payload_words, LANES * 2);

    let mut expected_payload = std::vec![0; payload_words];
    let expected = {
        let mut working_storage = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut expected_payload,
        );
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut working_storage,
            &mut symbols,
            &mut frames,
        )
    };
    assert_eq!(expected.error, 0, "sequential wide map: {expected:?}");
    assert_eq!(expected.value_kind, VALUE_UNSIGNED);
    assert_eq!(expected.values[0], 65_534);

    let mut actual_payload = std::vec![0; payload_words];
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let actual = {
        let mut working_storage = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut actual_payload,
        );
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut scratch = DependencyExecutionScratch::EMPTY;
        let mut dependency_executor = SequentialDependencyActionExecutor;
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut working_storage,
            &mut symbols,
            &mut frames,
            &mut scratch,
            &mut dependency_executor,
            &mut lane_executor,
        )
    };
    assert_eq!(actual.error, expected.error, "wide lane worker: {actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values, expected.values);
    assert_eq!(actual_payload, expected_payload);
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, LANES);
    assert_eq!(lane_executor.wide_calls, 2);
    assert_eq!(lane_executor.wide_lanes, LANES * 2);
}

#[test]
fn wide_working_storage_maps_preserve_each_vector_operation() {
    const LANES: usize = MAX_VECTOR_LANES + 1;
    let left = (0..LANES)
        .map(|lane| lane as f32 / 4.0 - 2.0)
        .collect::<std::vec::Vec<_>>();
    let right = (0..LANES)
        .map(|lane| 1.5 - lane as f32 / 8.0)
        .collect::<std::vec::Vec<_>>();
    let cases = [
        (
            &[PLUS][..],
            Some(f32_quote(&right)),
            None,
            left.iter()
                .zip(&right)
                .map(|(a, b)| a + b)
                .collect::<Vec<_>>(),
        ),
        (
            &[0xa9b2, 0xa831][..],
            Some(f32_quote(&right)),
            None,
            left.iter()
                .zip(&right)
                .map(|(a, b)| if b > a { *b } else { *a })
                .collect::<Vec<_>>(),
        ),
        (
            &[0xeb44, 0xa831][..],
            Some(f32_quote(&right)),
            None,
            left.iter()
                .zip(&right)
                .map(|(a, b)| if b < a { *b } else { *a })
                .collect::<Vec<_>>(),
        ),
        (
            &[MULTIPLY][..],
            None,
            Some(0.5),
            left.iter().map(|value| value * 0.5).collect::<Vec<_>>(),
        ),
        (
            &[SUBTRACT][..],
            None,
            Some(0.25),
            left.iter().map(|value| value - 0.25).collect::<Vec<_>>(),
        ),
        (
            &[DIVIDE][..],
            None,
            Some(2.0),
            left.iter().map(|value| value / 2.0).collect::<Vec<_>>(),
        ),
        (
            &[EXPONENTIAL][..],
            None,
            None,
            left.iter()
                .map(|value| programlet_exponential_f32(*value).expect("finite exponential"))
                .collect::<Vec<_>>(),
        ),
    ];

    for (verb, right_quote, scalar, expected_values) in cases {
        let mut words = std::vec::Vec::new();
        append_wide_vector_action_program(
            &mut words,
            f32_quote(&left),
            right_quote,
            scalar,
            verb,
            LANES,
        );
        let codelet_count = words.len() / CODELET_WORDS;
        let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
        build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
            .expect("routine directory");
        let mut bindings = [WorkingStorageBinding::EMPTY; 1];
        let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let (binding_count, name_count, payload_words) = discover_programlet_working_storage(
            &words,
            0,
            codelet_count,
            &mut bindings,
            &mut names,
        )
        .expect("working-storage declaration");
        assert_eq!(payload_words, LANES);

        let mut expected_payload = std::vec![0; payload_words];
        let expected = {
            let mut working = WorkingStorageView::new(
                &bindings[..binding_count],
                &names[..name_count],
                &mut expected_payload,
            );
            let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
            let mut frames = ProgramletStack::EMPTY;
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &StorageView::EMPTY,
                &mut working,
                &mut symbols,
                &mut frames,
            )
        };
        assert_eq!(
            expected.error, 0,
            "sequential action {verb:?}: {expected:?}"
        );
        let direct_expected = expected_values
            .iter()
            .map(|value| value.to_bits())
            .collect::<Vec<_>>();
        assert_eq!(expected_payload, direct_expected, "operation {verb:?}");

        let mut actual_payload = std::vec![0; payload_words];
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        let mut scratch = DependencyExecutionScratch::EMPTY;
        let mut dependency_executor = SequentialDependencyActionExecutor;
        let mut lane_executor = CountingLaneExecutor {
            calls: 0,
            lanes: 0,
            wide_calls: 0,
            wide_lanes: 0,
        };
        let actual = {
            let mut working = WorkingStorageView::new(
                &bindings[..binding_count],
                &names[..name_count],
                &mut actual_payload,
            );
            execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
                &words,
                0,
                codelet_count,
                DEFAULT_PROGRAMLET_STEP_BUDGET,
                &directory,
                0,
                &StorageView::EMPTY,
                &mut working,
                &mut symbols,
                &mut frames,
                &mut scratch,
                &mut dependency_executor,
                &mut lane_executor,
            )
        };
        assert_eq!(
            actual.error, expected.error,
            "worker action {verb:?}: {actual:?}"
        );
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.values, expected.values);
        assert_eq!(
            actual_payload, expected_payload,
            "worker operation {verb:?}"
        );
        assert_eq!(lane_executor.wide_calls, 1, "operation {verb:?}");
        assert_eq!(lane_executor.wide_lanes, LANES, "operation {verb:?}");
    }
}

#[test]
fn wide_working_storage_map_errors_leave_the_output_unchanged() {
    const LANES: usize = MAX_VECTOR_LANES + 1;
    let mut values = std::vec![0.0f32; LANES];
    values[LANES - 1] = 1000.0;
    let mut words = std::vec::Vec::new();
    append_wide_vector_action_program(
        &mut words,
        f32_quote(&values),
        None,
        None,
        &[EXPONENTIAL],
        LANES,
    );
    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let mut bindings = [WorkingStorageBinding::EMPTY; 1];
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let (binding_count, name_count, payload_words) =
        discover_programlet_working_storage(&words, 0, codelet_count, &mut bindings, &mut names)
            .expect("working-storage declaration");
    let mut expected_payload = std::vec![0; payload_words];
    let expected = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut expected_payload,
        );
        let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
        let mut frames = ProgramletStack::EMPTY;
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut working,
            &mut symbols,
            &mut frames,
        )
    };
    assert_eq!(expected.error, ERROR_FLOAT_DOMAIN);
    assert!(expected_payload.iter().all(|bits| *bits == 0));

    let mut actual_payload = std::vec![0; payload_words];
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut dependency_executor = SequentialDependencyActionExecutor;
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let actual = {
        let mut working = WorkingStorageView::new(
            &bindings[..binding_count],
            &names[..name_count],
            &mut actual_payload,
        );
        execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
            &words,
            0,
            codelet_count,
            DEFAULT_PROGRAMLET_STEP_BUDGET,
            &directory,
            0,
            &StorageView::EMPTY,
            &mut working,
            &mut symbols,
            &mut frames,
            &mut scratch,
            &mut dependency_executor,
            &mut lane_executor,
        )
    };
    assert_eq!(actual.error, expected.error);
    assert_eq!(actual_payload, expected_payload);
    assert_eq!(lane_executor.wide_calls, 1);
    assert_eq!(lane_executor.wide_lanes, LANES);
}

#[test]
fn maximum_index_program_is_a_parallel_lane_candidate() {
    let mut words = std::vec::Vec::new();
    append_argmax_program(
        &mut words,
        f32_quote(&[
            -0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0,
        ]),
    );
    assert!(has_programlet_vector_lane_candidate(
        &words,
        0,
        words.len() / CODELET_WORDS
    ));
}

#[test]
fn parallel_maximum_index_worker_matches_first_tie_sequential_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![-1.0f32; 128];
    values[63] = 100.0;
    values[64] = 100.0;
    append_argmax_program(&mut words, f32_quote(&values));
    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_UNSIGNED);
    assert_eq!(expected.values[0], 63);

    let codelet_count = words.len() / CODELET_WORDS;
    assert!(has_programlet_vector_lane_candidate(
        &words,
        0,
        codelet_count
    ));
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut dependency_executor = SequentialDependencyActionExecutor;
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
        &words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        &storage,
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );

    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, 128);
}

#[test]
fn parallel_maximum_value_worker_matches_sequential_semantics() {
    let mut words = std::vec::Vec::new();
    let mut values = std::vec![-1.0f32; 128];
    values[63] = 100.0;
    values[64] = 100.0;
    append_maximum_reduction_program(&mut words, f32_quote(&values), FLOAT_CLASS);
    let expected = run(&words);
    assert_eq!(expected.error, 0, "{expected:?}");
    assert_eq!(expected.value_kind, VALUE_FLOAT32);
    assert_eq!(f32::from_bits(expected.values[0]), 100.0);

    let codelet_count = words.len() / CODELET_WORDS;
    let mut directory = [0; PROGRAMLET_ROUTINE_DIRECTORY_WORDS];
    build_programlet_routine_directory_words(&words, 0, codelet_count, &mut directory)
        .expect("routine directory");
    let storage = StorageView::EMPTY;
    let mut working_payload = [];
    let mut working = WorkingStorageView::new(&[], &[], &mut working_payload);
    let mut symbols = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    let mut frames = ProgramletStack::EMPTY;
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let mut dependency_executor = SequentialDependencyActionExecutor;
    let mut lane_executor = CountingLaneExecutor {
        calls: 0,
        lanes: 0,
        wide_calls: 0,
        wide_lanes: 0,
    };
    let actual = execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors(
        &words,
        0,
        codelet_count,
        DEFAULT_PROGRAMLET_STEP_BUDGET,
        &directory,
        0,
        &storage,
        &mut working,
        &mut symbols,
        &mut frames,
        &mut scratch,
        &mut dependency_executor,
        &mut lane_executor,
    );

    assert_eq!(actual.error, expected.error, "{actual:?}");
    assert_eq!(actual.value_kind, expected.value_kind);
    assert_eq!(actual.values[0], expected.values[0]);
    assert_eq!(lane_executor.calls, 1);
    assert_eq!(lane_executor.lanes, 128);
}

#[test]
fn counted_maximum_quote_accepts_the_full_u16_lane_count() {
    let mut values = std::vec![-1.0f32; MAX_U16 as usize];
    values[65_533] = 100.0;
    values[65_534] = 100.0;
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f32_quote(&values));

    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 65_533);
}

#[test]
#[cfg(feature = "shader-f64")]
fn composes_stable_softmax_for_float64_vectors() {
    let mut words = std::vec::Vec::new();
    append_softmax_f64(&mut words, &[1.0, 2.0, 3.0]);

    let result = run(&words);

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_VECTOR_FLOAT64);
    assert_eq!(result.length, 3);
    let expected = [
        0.090_030_573_170_380_46_f64,
        0.244_728_471_054_797_64,
        0.665_240_955_774_821_8,
    ];
    for (index, expected) in expected.into_iter().enumerate() {
        let bits =
            u64::from(result.values[index * 2]) | (u64::from(result.values[index * 2 + 1]) << 32);
        let actual = f64::from_bits(bits);
        assert!((actual - expected).abs() < 1e-12, "lane {index}: {actual}");
    }

    let mut extreme_words = std::vec::Vec::new();
    append_softmax_f64(&mut extreme_words, &[f64::MAX, -f64::MAX]);
    let extreme = run(&extreme_words);
    assert_eq!(extreme.error, 0, "{extreme:?}");
    for (index, expected) in [1.0, 0.0].into_iter().enumerate() {
        let bits =
            u64::from(extreme.values[index * 2]) | (u64::from(extreme.values[index * 2 + 1]) << 32);
        assert_eq!(f64::from_bits(bits), expected);
    }
}

#[test]
#[cfg(feature = "shader-f64")]
fn maximum_with_unsigned_output_supports_float64_and_first_tie() {
    let mut words = std::vec::Vec::new();
    append_argmax_program(&mut words, f64_quote(&[4.0, 9.0, 9.0, -2.0]));
    let result = run(&words);
    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_UNSIGNED);
    assert_eq!(result.values[0], 1);
}

#[cfg(feature = "shader-f64")]
#[test]
fn float64_vector_operations_use_the_lane_worker_and_match_sequential_semantics() {
    const ADD: &[u32] = &[PLUS];
    const MAXIMUM: &[u32] = &[0xa9b2, 0xa831];
    const MINIMUM: &[u32] = &[0xeb44, 0xa831];
    const VECTOR_MULTIPLY: &[u32] = &[MULTIPLY];
    const SUBTRACT: &[u32] = &[0xabd2];
    const DIVIDE: &[u32] = &[0x8893];
    const EXPONENTIAL: &[u32] = &[0x8c29];

    let left = [1.25, -3.5, 0.0];
    let right = [2.0, -4.0, 1.0];
    let cases: [(&[u32], Option<&[f64]>, Option<f64>, &[f64]); 7] = [
        (ADD, Some(&right), None, &left),
        (MAXIMUM, Some(&right), None, &left),
        (MINIMUM, Some(&right), None, &left),
        (VECTOR_MULTIPLY, None, Some(2.0), &left),
        (SUBTRACT, None, Some(2.0), &left),
        (DIVIDE, None, Some(2.0), &left),
        (EXPONENTIAL, None, None, &left),
    ];

    for (verb, other_vector, scalar, input) in cases {
        let mut words = std::vec::Vec::new();
        append_f64_vector_operation(&mut words, input, other_vector, scalar, verb);
        let expected = run(&words);
        assert_eq!(expected.error, 0, "verb {verb:?}: {expected:?}");

        let (actual, calls, lanes) = run_with_counting_lane_executor(&words);
        assert_eq!(actual.error, expected.error, "verb {verb:?}: {actual:?}");
        assert_eq!(actual.value_kind, expected.value_kind);
        assert_eq!(actual.length, expected.length);
        assert_eq!(actual.values, expected.values, "verb {verb:?}");
        assert_eq!(calls, 1, "verb {verb:?} bypassed the lane worker");
        assert_eq!(lanes, input.len(), "verb {verb:?}");
    }
}

fn append_u16_echo_program(words: &mut std::vec::Vec<u32>, values: &[u16]) {
    let mut definition = std::vec![NAME_TYPE, ANSWER_ROUTINE, NOMINATIVE];
    definition.extend(typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &WORD_FORM_NAME));
    definition.push(SOURCE);
    definition.extend(typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &[ANSWER_NAME]));
    definition.extend([DESTINATION, CEREMONY, MOOD_DEFINITION]);
    append_auto(words, &definition);

    let mut returned = typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &WORD_FORM_NAME);
    returned.extend([NOMINATIVE, MOOD_RETURN]);
    append_auto(words, &returned);
    append_auto(
        words,
        &[
            NAME_TYPE,
            ANSWER_ROUTINE,
            NOMINATIVE,
            CEREMONY,
            MOOD_PARAGRAPH,
        ],
    );

    let mut invocation = std::vec![0x8e1d, values.len() as u32];
    invocation.extend(values.iter().map(|value| *value as u32));
    invocation.push(SOURCE);
    invocation.extend(typed_name(&[VECTOR_GRAMMAR, NUMBER_TYPE], &[ANSWER_NAME]));
    invocation.push(DESTINATION);
    invocation.extend([ANSWER_ROUTINE, DEONTIC]);
    append_auto(words, &invocation);
}

#[test]
fn programlet_returns_a_typed_u16_vector_for_pyac_words() {
    let mut words = std::vec::Vec::new();
    append_u16_echo_program(&mut words, &[0xaaa2, 0x8a28]);

    let result = run(&words);

    assert_eq!(result.error, 0, "{result:?}");
    assert_eq!(result.value_kind, VALUE_VECTOR_U16);
    assert_eq!(result.length, 2);
    assert_eq!(&result.values[..2], &[0xaaa2, 0x8a28]);
}
