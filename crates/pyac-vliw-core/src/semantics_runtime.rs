#![no_std]
// The GPU path reads codelet words through unchecked indexing: bounds checks on
// every word in the inner loop are the difference between a usable and unusable
// kernel on a device. Each site carries a SAFETY note and callers validate the
// codelet range first. `deny` rather than `forbid`, so a new site must be added
// deliberately with an allowance.
#![deny(unsafe_code)]
// Programlet execution threads the same machine-state handles through every
// step: the sentence, the symbol table, local slots, vector slots, working
// storage, immutable storage, and the frame index. Those are the machine's
// registers, not a parameter list to refactor into a struct — bundling them
// would hide which step touches which part of the state, and the whole point of
// this module is that each step's reads are visible. Allowed once for the crate
// rather than at a hundred sites, so a genuinely accidental wide signature does
// not hide among intentional ones.
#![allow(clippy::too_many_arguments)]
#[path = "semantics_runtime/vocabulary.rs"]
mod vocabulary;
#[path = "semantics_runtime/error_identity.rs"]
pub mod error_identity;
#[path = "semantics_runtime/word_input.rs"]
mod word_input;
pub use vocabulary::*;
pub use word_input::VliwWord;
use word_input::input_word_unchecked;

#[path = "semantics_runtime/fixed_array.rs"]
mod fixed_array;
pub(crate) use fixed_array::FixedArrayAccess;

#[cfg(test)]
extern crate std;

#[cfg(target_arch = "spirv")]
#[derive(Clone, Copy)]
struct FixedArrayRead<T: Copy> {
    value: T,
    valid: bool,
}

#[cfg(target_arch = "spirv")]
#[inline(always)]
fn fixed_array_read<A: FixedArrayAccess>(array: &A, index: usize) -> FixedArrayRead<A::Item> {
    let mut value = array.first();
    let valid = array.read_at(index, &mut value);
    FixedArrayRead { value, valid }
}

#[cfg(target_arch = "spirv")]
#[inline(always)]
fn fixed_array_write<A: FixedArrayAccess>(array: &mut A, index: usize, value: A::Item) -> bool {
    array.write_at(index, value)
}

include!("semantics_runtime/array_access.rs");

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramletSection {
    pub codelet_start: u32,
    pub codelet_count: u32,
    pub name_length: u32,
    pub name_words: [u32; MAX_PROGRAMLET_SECTION_NAME_WORDS],
}

impl ProgramletSection {
    pub const EMPTY: Self = Self {
        codelet_start: 0,
        codelet_count: 0,
        name_length: 0,
        name_words: [0; MAX_PROGRAMLET_SECTION_NAME_WORDS],
    };
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoreResult {
    pub value_kind: u32,
    pub error: u32,
    pub length: u32,
    pub consumed_codelets: u32,
    pub values: [u32; RESULT_WORDS],
}

impl CoreResult {
    pub const fn empty() -> Self {
        Self {
            value_kind: 0,
            error: 0,
            length: 0,
            consumed_codelets: 0,
            values: [0; RESULT_WORDS],
        }
    }

    pub const fn failure(error: u32, consumed_codelets: u32) -> Self {
        Self {
            error,
            consumed_codelets,
            ..Self::empty()
        }
    }

    fn scalar(kind: u32, low: u32, high: u32, consumed_codelets: u32) -> Self {
        let mut result = Self::empty();
        result.value_kind = kind;
        result.length = 1;
        result.consumed_codelets = consumed_codelets;
        result.values[0] = low;
        result.values[1] = high;
        result
    }
}

/// Validated counted-loop range for the supported lane-parallel projection
/// form. The `end_index` is exclusive in the direction of travel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProgramletLoopPlan {
    pub start_index: u32,
    pub end_index: u32,
    pub output_width: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NumericLocalSlot {
    pub name_offset: u32,
    pub name_length: u32,
    pub value: u32,
    pub value_high: u32,
    pub kind: u32,
    pub value_kind: u32,
}

impl NumericLocalSlot {
    pub const EMPTY: Self = Self {
        name_offset: 0,
        name_length: 0,
        value: 0,
        value_high: 0,
        kind: 0,
        value_kind: 0,
    };
}

#[derive(Clone, Copy)]
struct SentenceField {
    role: u32,
    start: usize,
    length: usize,
}

impl SentenceField {
    const EMPTY: Self = Self {
        role: 0,
        start: 0,
        length: 0,
    };
}

#[derive(Clone, Copy)]
struct ParsedSentence {
    fields: [SentenceField; MAX_SENTENCE_FIELDS],
    field_count: usize,
    verb_start: usize,
    verb_length: usize,
    mood: u32,
}

/// One decoded field: its case role and the payload span it covers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodedField {
    /// The case word that closed the field, e.g. `NOMINATIVE` (`na`).
    pub case: u32,
    /// Payload span, in words within the sentence.
    pub start: usize,
    pub length: usize,
}

/// The structural shape of one sentence: fields, verb span, and mood.
///
/// This is what decoding means here. It involves no execution and no handler:
/// a sentence is well formed or not by its word layout alone.
#[derive(Clone, Copy, Debug)]
pub struct DecodedSentence {
    fields: [DecodedField; MAX_SENTENCE_FIELDS],
    field_count: usize,
    verb_start: usize,
    verb_length: usize,
    mood: u32,
}

impl DecodedSentence {
    /// The decoded fields, in sentence order.
    pub fn fields(&self) -> &[DecodedField] {
        &self.fields[..self.field_count]
    }

    /// The field closed by `case`, if the sentence has one.
    pub fn field(&self, case: u32) -> Option<&DecodedField> {
        self.fields().iter().find(|field| field.case == case)
    }

    /// The verb payload span.
    pub fn verb(&self) -> (usize, usize) {
        (self.verb_start, self.verb_length)
    }

    /// The mood word that terminated the sentence.
    pub fn mood(&self) -> u32 {
        self.mood
    }
}

/// Decode the sentence starting at codelet `start`.
///
/// Returns the decoded shape and the number of payload words; the words
/// themselves stay in the caller's slice and are addressed through the field
/// and verb spans, so nothing is copied. This is a structural read: no
/// execution, and no handler is involved.
pub fn decode_sentence(
    words: &[u32],
    codelet_count: usize,
    start: usize,
) -> Result<(DecodedSentence, usize), u32> {
    let (token_count, _) = sentence::collect_sentence(words, codelet_count, start)?;
    let view = SentenceView::new(words, start, token_count);
    let mut parsed = ParsedSentence::empty();
    let error = sentence::parse_sentence(&view, &mut parsed);
    if error != 0 {
        return Err(error);
    }
    Ok((DecodedSentence::from(&parsed), token_count))
}

impl From<&ParsedSentence> for DecodedSentence {
    fn from(parsed: &ParsedSentence) -> Self {
        let mut fields = [DecodedField {
            case: 0,
            start: 0,
            length: 0,
        }; MAX_SENTENCE_FIELDS];
        for index in 0..parsed.field_count {
            let field = parsed.fields[index];
            fields[index] = DecodedField {
                case: field.role,
                start: field.start,
                length: field.length,
            };
        }
        Self {
            fields,
            field_count: parsed.field_count,
            verb_start: parsed.verb_start,
            verb_length: parsed.verb_length,
            mood: parsed.mood,
        }
    }
}

impl ParsedSentence {
    const fn empty() -> Self {
        Self {
            fields: [SentenceField::EMPTY; MAX_SENTENCE_FIELDS],
            field_count: 0,
            verb_start: 0,
            verb_length: 0,
            mood: 0,
        }
    }

    fn field(&self, role: u32) -> Option<SentenceField> {
        let mut index = 0;
        while index < self.field_count {
            let fields = self.fields;
            let field = array_at!(fields, index);
            if field.role == role {
                return Some(field);
            }
            index += 1;
        }
        None
    }
}

#[derive(Clone, Copy)]
struct BooleanEvalFrame {
    start: usize,
    end: usize,
    right_start: usize,
    right_end: usize,
    state: u32,
    operator: u32,
    left_value: u32,
}

impl BooleanEvalFrame {
    const EMPTY: Self = Self {
        start: 0,
        end: 0,
        right_start: 0,
        right_end: 0,
        state: 0,
        operator: 0,
        left_value: 0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NameSpan {
    pub(crate) start: usize,
    pub(crate) length: usize,
}

impl NameSpan {
    const EMPTY: Self = Self {
        start: 0,
        length: 0,
    };
}

#[derive(Clone, Copy)]
struct ProgramletNumber {
    bits: u32,
    high: u32,
    kind: u32,
}

impl ProgramletNumber {
    const EMPTY: Self = Self {
        bits: 0,
        high: 0,
        kind: 0,
    };
}

#[path = "semantics_runtime/boolean.rs"]
mod boolean;
#[path = "semantics_runtime/canonical_signature.rs"]
mod canonical_signature;
#[path = "semantics_runtime/conditional.rs"]
mod conditional;
#[path = "semantics_runtime/dependency_execution.rs"]
mod dependency_execution;
#[path = "semantics_runtime/dependency_normalizer.rs"]
mod dependency_normalizer;
#[path = "semantics_runtime/dependency_scheduler.rs"]
mod dependency_scheduler;
#[path = "semantics_runtime/dispatch.rs"]
mod dispatch;
#[path = "semantics_runtime/embedding_lookup.rs"]
mod embedding_lookup;
#[path = "semantics_runtime/fixed16.rs"]
mod fixed16;
#[path = "semantics_runtime/float.rs"]
mod float;
#[path = "semantics_runtime/iwsp_vector_ops.rs"]
mod iwsp_vector_ops;
#[path = "semantics_runtime/mutable_vector.rs"]
mod mutable_vector;
#[path = "semantics_runtime/named_vector.rs"]
mod named_vector;
#[path = "semantics_runtime/numeric.rs"]
mod numeric;
#[path = "semantics_runtime/pluk_tlas.rs"]
mod pluk_tlas;
#[path = "semantics_runtime/programlet_actions.rs"]
mod programlet_actions;
#[path = "semantics_runtime/programlet_arguments.rs"]
mod programlet_arguments;
#[path = "semantics_runtime/programlet_branch.rs"]
mod programlet_branch;
#[path = "semantics_runtime/programlet_composition_actions.rs"]
mod programlet_composition_actions;
#[path = "semantics_runtime/programlet_dispatch_index.rs"]
mod programlet_dispatch_index;
#[path = "semantics_runtime/programlet_dispatch_signature.rs"]
mod programlet_dispatch_signature;
#[path = "semantics_runtime/programlet_effects.rs"]
mod programlet_effects;
#[path = "semantics_runtime/programlet_embedding_lookup.rs"]
mod programlet_embedding_lookup;
#[path = "semantics_runtime/programlet_entrypoints.rs"]
mod programlet_entrypoints;
#[path = "semantics_runtime/programlet_execute.rs"]
mod programlet_execute;
#[path = "semantics_runtime/programlet_execute_call.rs"]
mod programlet_execute_call;
#[path = "semantics_runtime/programlet_execute_declare.rs"]
mod programlet_execute_declare;
#[path = "semantics_runtime/programlet_execute_paragraph.rs"]
mod programlet_execute_paragraph;
#[path = "semantics_runtime/programlet_execute_return.rs"]
mod programlet_execute_return;
#[path = "semantics_runtime/programlet_execute_setup.rs"]
mod programlet_execute_setup;
#[path = "semantics_runtime/programlet_frame.rs"]
mod programlet_frame;
#[path = "semantics_runtime/programlet_lane_executor.rs"]
mod programlet_lane_executor;
#[path = "semantics_runtime/programlet_numeric_types.rs"]
mod programlet_numeric_types;
#[path = "semantics_runtime/programlet_sections.rs"]
mod programlet_sections;
#[path = "semantics_runtime/programlet_standard_deviation.rs"]
mod programlet_standard_deviation;
#[path = "semantics_runtime/programlet_symbols.rs"]
mod programlet_symbols;
#[path = "semantics_runtime/programlet_values.rs"]
mod programlet_values;
#[path = "semantics_runtime/programlet_vector_actions.rs"]
mod programlet_vector_actions;
#[path = "semantics_runtime/programlet_vector_composition.rs"]
mod programlet_vector_composition;
#[path = "semantics_runtime/programlet_vector_storage.rs"]
mod programlet_vector_storage;
#[path = "semantics_runtime/programlet_vector_values.rs"]
mod programlet_vector_values;
#[path = "semantics_runtime/scalar_product.rs"]
mod scalar_product;
#[path = "semantics_runtime/sentence.rs"]
mod sentence;
#[path = "semantics_runtime/sentence_encode.rs"]
mod sentence_encode;
#[path = "semantics_runtime/text_encode.rs"]
pub mod text_encode;
#[path = "semantics_runtime/word_code.rs"]
pub mod word_code;

pub use sentence_encode::{
    Codelets, EncodeError, EncodeField, EncodeSentence, EncodedWord, SentenceWords, is_field_case,
    is_sentence_mood, validate as validate_encode,
};
pub use text_encode::GRAMMATICAL_CASE_WORDS;
pub use text_encode::{ParseError, encode_sentence, first_word_length, MOOD_WORDS, DEPENDENT_CLAUSE_WORDS, NUMBER_QUANTITY_WORDS};

/// The uniqueness bit assigned to one grammatical case, or zero when it is not
/// a case recognized as a sentence field boundary.
pub(crate) const fn case_role_bit(case: u32) -> u64 {
    let mut index = 0;
    while index < GRAMMATICAL_CASE_WORDS.len() {
        if GRAMMATICAL_CASE_WORDS[index] == case {
            return 1u64 << index;
        }
        index += 1;
    }
    0
}
#[cfg(test)]
#[path = "semantics_runtime/sentence_parse_state.rs"]
mod sentence_parse_state;
#[path = "semantics_runtime/signature_dispatch.rs"]
mod signature_dispatch;
#[path = "semantics_runtime/storage_sections.rs"]
mod storage_sections;
#[path = "semantics_runtime/storage_vector.rs"]
mod storage_vector;
#[path = "semantics_runtime/storage_view.rs"]
mod storage_view;
#[path = "semantics_runtime/vector_argmax.rs"]
mod vector_argmax;
#[path = "semantics_runtime/vector_group.rs"]
mod vector_group;
#[path = "semantics_runtime/working_storage.rs"]
mod working_storage;

use boolean::{boolean_comparison, boolean_composition, evaluate_boolean_expression_with_env};
use conditional::conditional;
pub use dependency_execution::{
    DependencyActionCompletion, DependencyActionExecutor, DependencyExecutionScratch,
    SequentialDependencyActionExecutor, execute_scheduled_local_actions,
    execute_scheduled_local_actions_with_executor, has_dependency_action_run,
};
pub use dependency_normalizer::{
    DependencyGraphShape, MAX_DEPENDENCY_PROGRAMLET_NODES, NamedDependencyBinding,
    collect_programlet_dependency_bindings, normalize_programlet_dependency_nodes,
};
pub use dependency_scheduler::{
    BINDING_ARGUMENT, BINDING_EXTERNAL_STORAGE, BINDING_LOOP_REGISTER, BINDING_NUMERIC_LOCAL,
    BINDING_VECTOR_LOCAL, BINDING_WORKING_STORAGE, BindingIdentity, DependencyNode,
    MAX_DEPENDENCY_NODE_REFERENCES, ReferenceIdentityTable, VersionedBinding,
    build_dependency_waves, complete_dependency_node, complete_dependency_ready_wave,
    initialize_dependency_ready_queue, take_dependency_ready_node, take_dependency_ready_wave,
};
pub use dispatch::{interpret_group, interpret_group_with_storage};
use float::single_codelet;
use mutable_vector::mutable_vector_declaration;
pub use numeric::apply_number_operator;
use numeric::{
    arithmetic, boolean_literal, invert, literal, number_operator, vector_arithmetic, word,
    zero_tail,
};
pub use programlet_actions::{
    PROGRAMLET_DEPENDENCY_ACTION_BOOLEAN_COPY, PROGRAMLET_DEPENDENCY_ACTION_NUMBER,
    PROGRAMLET_DEPENDENCY_ACTION_TEXT, PROGRAMLET_DEPENDENCY_ACTION_VECTOR,
    ProgramletDependencyAction, ProgramletDependencyActionResult,
    evaluate_programlet_dependency_action,
};
use programlet_actions::{
    apply_programlet_boolean_action, apply_programlet_number_action,
    prepare_programlet_dependency_action,
};
use programlet_arguments::{capture_programlet_arguments, validate_programlet_arguments};
use programlet_branch::{
    ProgramletConditionalActionArms, first_present_operand,
    parse_programlet_conditional_action_arms, parse_programlet_dependency_sentence,
    programlet_branch, read_optional_programlet_number, rebase_programlet_sentence,
    unsigned_programlet_operand,
};
use programlet_composition_actions::{
    apply_programlet_composition_action, is_programlet_composition_action,
};
pub use programlet_dispatch_index::PROGRAMLET_ROUTINE_DIRECTORY_WORDS;
#[cfg(not(target_arch = "spirv"))]
pub use programlet_dispatch_index::build_programlet_routine_directory_words;
#[cfg(target_arch = "spirv")]
use programlet_dispatch_index::read_programlet_routine_directory_header;
use programlet_dispatch_index::resolve_programlet_routine;
#[cfg(not(target_arch = "spirv"))]
use programlet_dispatch_index::validate_programlet_routine_directory_words;
use programlet_embedding_lookup::{
    apply_programlet_embedding_lookup, is_programlet_embedding_lookup,
};
#[cfg(not(target_arch = "spirv"))]
pub use programlet_entrypoints::{execute_numeric_programlet, execute_numeric_programlet_at};
pub use programlet_entrypoints::{
    execute_numeric_programlet_at_with_directory_words,
    execute_numeric_programlet_at_with_directory_words_and_storage,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_at_loop_iteration,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_executor,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_dependency_scratch,
    execute_numeric_programlet_at_with_directory_words_and_storage_and_working_storage_with_worker_executors,
    plan_parallel_programlet_loop,
};
use programlet_execute_call::execute_programlet_call;
use programlet_execute_declare::declare_programlet_local;
use programlet_execute_paragraph::close_programlet_paragraph;
use programlet_execute_return::execute_programlet_return;
use programlet_execute_setup::initialize_numeric_programlet;
#[cfg(test)]
use programlet_execute_setup::last_programlet_sentence_start;
#[cfg(test)]
use programlet_frame::VECTOR_SOURCE_QUOTE;
pub use programlet_frame::{
    ProgramletArgument, ProgramletFrame, ProgramletStack, ProgramletVectorSlot,
};
use programlet_frame::{
    clear_programlet_frame, frame_row, frame_row_is_valid, frame_row_mut, load_frame_row,
    store_frame_row,
};
#[cfg(feature = "shader-f64")]
pub use programlet_lane_executor::ProgramletF64Input;
pub use programlet_lane_executor::{
    ProgramletF32Input, ProgramletF32Map, ProgramletF32Operation, ProgramletLaneExecutor,
    SequentialProgramletLaneExecutor, has_programlet_vector_lane_candidate,
};
use programlet_numeric_types::{
    compare_programlet_numbers, comparison_operands_compatible, number_kind_matches,
    programlet_type_matches,
};
pub use programlet_sections::{
    has_programlet_section_header, is_numeric_programlet, is_numeric_programlet_at,
    scan_numeric_programlet_sections,
};
use programlet_symbols::{
    find_local_slot, find_local_slot_in_storage, is_ceremony_definition, is_public_ceremony,
    names_equal, store_name, store_name_from_slice,
};
use programlet_values::{
    argument_value, comparison_operand, loop_iterations, optional_number_field,
    resolve_programlet_value, set_loop_index_argument, set_loop_register_argument,
    write_programlet_call_result,
};
pub use programlet_vector_actions::programlet_exponential_f32;
#[cfg(feature = "shader-f64")]
pub use programlet_vector_actions::programlet_exponential_f64;
use programlet_vector_actions::{apply_programlet_vector_action, is_programlet_vector_action};
use programlet_vector_composition::{
    apply_programlet_vector_select, declare_programlet_vector_local,
    is_programlet_dot_product_store, is_programlet_vector_declaration, is_programlet_vector_select,
};
use programlet_vector_values::{
    ProgramletVectorValue, programlet_field_is_vector, programlet_vector_argument_reference,
    read_programlet_float, read_programlet_vector, write_programlet_scalar,
    write_programlet_vector, write_programlet_vector_result,
};
use sentence::{
    SentenceView, collect_sentence, collect_sentence_at, contains_marked_token,
    embedded_clause_range, name_span, next_sentence_is_paragraph_end, parse_sentence,
    parse_sentence_range, typed_name_span, typed_output_name,
};
pub use storage_sections::{StorageSectionRange, scan_storage_sections};
pub use storage_view::{STORAGE_BINDING_WORDS, StorageView};
pub use working_storage::{
    MAX_PROGRAMLET_WORKING_STORAGE_BINDINGS, WORKING_STORAGE_BINDING_WORDS, WorkingStorageBinding,
    WorkingStorageView, discover_programlet_working_storage,
};
#[cfg(test)]
#[path = "semantics_runtime/tests.rs"]
mod tests;
