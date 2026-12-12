//! Programlet dependency-normalizer tests, grouped by the feature each
//! module exercises.
//!
//! The shared fixture vocabulary lives here: the sentence builders, the
//! sequential action runner, the evaluating executor, and the initial
//! numeric frame. Each concern is a module below. The split regroups the
//! same code; no assertion moved out of the test run.

use super::super::dependency_execution::execute_scheduled_local_actions;
use super::super::dependency_execution::{
    execute_scheduled_local_actions_with_executor, DependencyActionExecutor,
};
use super::super::dependency_normalizer::{
    collect_programlet_dependency_bindings, normalize_programlet_dependency_nodes,
    NamedDependencyBinding, MAX_DEPENDENCY_PROGRAMLET_BINDINGS,
    MAX_DEPENDENCY_PROGRAMLET_IDENTITIES,
};
use super::super::dependency_scheduler::{
    build_dependency_waves, BindingIdentity, DependencyNode, VersionedBinding,
    BINDING_NUMERIC_LOCAL, BINDING_WORKING_STORAGE,
};
use super::*;

#[path = "dependency_normalizer/conditional_join.rs"]
mod conditional_join;
#[path = "dependency_normalizer/frame_bindings.rs"]
mod frame_bindings;
#[path = "dependency_normalizer/inline_vectors.rs"]
mod inline_vectors;
#[path = "dependency_normalizer/main_programlet_path.rs"]
mod main_programlet_path;
#[path = "dependency_normalizer/perlative_channels.rs"]
mod perlative_channels;
#[path = "dependency_normalizer/scheduled_captures.rs"]
mod scheduled_captures;
#[path = "dependency_normalizer/terminal_return.rs"]
mod terminal_return;
#[path = "dependency_normalizer/vector_eligibility.rs"]
mod vector_eligibility;
#[path = "dependency_normalizer/wave_execution.rs"]
mod wave_execution;
#[path = "dependency_normalizer/wave_normalization.rs"]
mod wave_normalization;

fn append_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32], boundaries: &[usize]) {
    for (index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
        let final_codelet = index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
        let offset = index * (CODELET_WORDS - 1);
        let mut codelet = [0u32; CODELET_WORDS];
        codelet[0] = u32::from(final_codelet);
        codelet[1..chunk.len() + 1].copy_from_slice(chunk);
        for (slot, _) in chunk.iter().enumerate() {
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        words.extend(codelet);
    }
}

fn append_program_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
    let boundaries: std::vec::Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| {
            matches!(
                *token,
                NOMINATIVE
                    | ACCUSATIVE
                    | ESSIVE
                    | LOCATIVE
                    | DESTINATION
                    | SOURCE
                    | COMITATIVE
                    | INSTRUMENTAL
                    | PERLATIVE
                    | SEQUENCE_WAY
                    | REALIS
                    | DEONTIC
                    | MOOD_DEFINITION
                    | MOOD_RETURN
                    | MOOD_PARAGRAPH
            )
            .then_some(index)
        })
        .collect();
    append_sentence(words, tokens, &boundaries);
}

fn execute_action(
    words: &[u32],
    sentence_index: usize,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    frames: &mut ProgramletStack,
) {
    let codelet_count = words.len() / CODELET_WORDS;
    let (token_count, _) =
        collect_sentence_at(words, codelet_count, 0, codelet_count, sentence_index)
            .expect("action sentence boundaries");
    let view = SentenceView::new(words, sentence_index, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(parse_sentence(&view, &mut sentence), 0);
    super::super::apply_programlet_number_action(&sentence, &view, names, frames, 0)
        .expect("numeric action executes");
}

struct EvaluatingExecutor {
    batch_sizes: std::vec::Vec<usize>,
}

impl DependencyActionExecutor for EvaluatingExecutor {
    fn execute_wave(
        &mut self,
        actions: &[super::super::programlet_actions::ProgramletDependencyAction],
        results: &mut [super::super::programlet_actions::ProgramletDependencyActionResult],
    ) -> Result<(), u32> {
        assert_eq!(actions.len(), results.len());
        self.batch_sizes.push(actions.len());
        for (action, result) in actions.iter().zip(results) {
            *result =
                super::super::programlet_actions::evaluate_programlet_dependency_action(*action);
            if result.error != 0 {
                return Err(result.error);
            }
        }
        Ok(())
    }
}

fn initial_numeric_frame() -> ProgramletStack {
    let mut frames = ProgramletStack::EMPTY;
    frames.slots[0][2] = NumericLocalSlot {
        name_offset: 0,
        name_length: 1,
        value: 0,
        value_high: 0,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
    };
    frames.slots[0][7] = NumericLocalSlot {
        name_offset: 1,
        name_length: 1,
        value: 0,
        value_high: 0,
        kind: 1,
        value_kind: VALUE_UNSIGNED,
    };
    frames
}
