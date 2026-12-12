//! A conditional join unions the predicate and the selected branch's effects into one dependency graph.

use super::*;

#[test]
fn conditional_join_unions_predicate_and_branch_effects() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;

    fn append_long_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32]) {
        let boundaries = [
            NOMINATIVE,
            ACCUSATIVE,
            SOURCE,
            DESTINATION,
            CONDITIONAL,
            DEONTIC,
        ];
        for (chunk_index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
            let final_codelet = chunk_index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
            let mut codelet = [0u32; CODELET_WORDS];
            codelet[0] = u32::from(final_codelet);
            codelet[1..chunk.len() + 1].copy_from_slice(chunk);
            for (slot, token) in chunk.iter().enumerate() {
                if boundaries.contains(token) == final_codelet {
                    codelet[0] |= 1 << (slot + 1);
                }
            }
            words.extend(codelet);
        }
    }

    let mut words = std::vec::Vec::new();
    for (name, value) in [(X, 3), (Y, 5)] {
        append_sentence(
            &mut words,
            &[
                NUMBER_QUOTE,
                value,
                ACCUSATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                name,
                DESTINATION,
                PLUS,
                DEONTIC,
            ],
            &[2, 6, 8],
        );
    }
    append_long_sentence(
        &mut words,
        &[
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            SOURCE,
            TINY,
            CONDITIONAL,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            SUBTRACT,
            DEONTIC,
        ],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            1,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            0x4c11,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 10, 12],
    );

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..3].copy_from_slice(&[X, Y, 0x4c11]);
    let mut sequential = initial_numeric_frame();
    sequential.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let codelet_count = words.len() / CODELET_WORDS;
    assert!(has_dependency_action_run(&words, 0, codelet_count));
    execute_action(&words, 0, &names, &mut sequential);
    execute_action(&words, 1, &names, &mut sequential);
    let (token_count, next) = collect_sentence_at(&words, codelet_count, 0, codelet_count, 2)
        .expect("conditional sentence is well formed");
    assert_eq!(next, 4);
    let conditional_view = SentenceView::new(&words, 2, token_count);
    let mut conditional = ParsedSentence::empty();
    assert_eq!(
        parse_programlet_dependency_sentence(&conditional_view, &mut conditional),
        0
    );
    let arguments = array_at!(sequential.arguments, 0);
    let mut selected = ParsedSentence::empty();
    let mut has_selected_action = false;
    assert_eq!(
        programlet_branch(
            &conditional_view,
            &names,
            &arguments,
            &sequential.slots[0],
            &mut selected,
            &mut has_selected_action,
        ),
        0
    );
    assert!(has_selected_action);
    apply_programlet_number_action(&selected, &conditional_view, &names, &mut sequential, 0)
        .expect("the selected branch executes in source order");
    execute_action(&words, 4, &names, &mut sequential);

    let mut scheduled = initial_numeric_frame();
    scheduled.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut scratch = DependencyExecutionScratch::EMPTY;
    let shape = execute_scheduled_local_actions(
        &words,
        0,
        codelet_count,
        0,
        codelet_count,
        0,
        0,
        32,
        &names,
        &mut scheduled,
        &mut scratch,
    )
    .expect("conditional effects form a valid graph")
    .expect("the same-destination conditional is schedulable");

    assert_eq!(shape.node_count, 4);
    assert_eq!(shape.step_count, 5);
    assert_eq!(&scratch.wave_offsets[..4], &[0, 2, 3, 4]);
    assert_eq!(scheduled.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(scheduled.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(scheduled.slots[0][2].value, 5);
    assert_eq!(scheduled.slots[0][7].value, 5);
    assert_eq!(scheduled.slots[0][12].value, sequential.slots[0][12].value);
    assert_eq!(scheduled.slots[0][12].value, 6);

    let mut under_budget = initial_numeric_frame();
    under_budget.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut under_budget_scratch = DependencyExecutionScratch::EMPTY;
    assert!(execute_scheduled_local_actions(
        &words,
        0,
        codelet_count,
        0,
        codelet_count,
        0,
        0,
        4,
        &names,
        &mut under_budget,
        &mut under_budget_scratch,
    )
    .expect("an over-budget graph declines scheduling")
    .is_none());
    assert_eq!(under_budget.slots[0][2].value, 0);
    assert_eq!(under_budget.slots[0][7].value, 0);
    assert_eq!(under_budget.slots[0][12].value, 0);

    let mut false_words = words.clone();
    false_words[conditional_view.word_index(8)] = GIANT;
    let false_view = SentenceView::new(&false_words, 2, token_count);
    let mut sequential_false = initial_numeric_frame();
    sequential_false.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    execute_action(&false_words, 0, &names, &mut sequential_false);
    execute_action(&false_words, 1, &names, &mut sequential_false);
    let arguments = array_at!(sequential_false.arguments, 0);
    assert_eq!(
        programlet_branch(
            &false_view,
            &names,
            &arguments,
            &sequential_false.slots[0],
            &mut selected,
            &mut has_selected_action,
        ),
        0
    );
    assert!(has_selected_action);
    apply_programlet_number_action(&selected, &false_view, &names, &mut sequential_false, 0)
        .expect("the false arm executes in source order");
    execute_action(&false_words, 4, &names, &mut sequential_false);

    let mut scheduled_false = initial_numeric_frame();
    scheduled_false.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut false_scratch = DependencyExecutionScratch::EMPTY;
    assert!(execute_scheduled_local_actions(
        &false_words,
        0,
        codelet_count,
        0,
        codelet_count,
        0,
        0,
        32,
        &names,
        &mut scheduled_false,
        &mut false_scratch,
    )
    .expect("false-branch dependency graph is valid")
    .is_some());
    assert_eq!(
        scheduled_false.slots[0][2].value,
        sequential_false.slots[0][2].value
    );
    assert_eq!(
        scheduled_false.slots[0][12].value,
        sequential_false.slots[0][12].value
    );
    assert_eq!(scheduled_false.slots[0][2].value, 1);
    assert_eq!(scheduled_false.slots[0][12].value, 2);

    let mut different_targets = false_words.clone();
    different_targets[false_view.word_index(24)] = Y;
    let mut rejected = initial_numeric_frame();
    rejected.slots[0][12] = NumericLocalSlot {
        name_offset: 2,
        name_length: 1,
        value_kind: VALUE_UNSIGNED,
        kind: 1,
        ..NumericLocalSlot::EMPTY
    };
    let mut rejected_scratch = DependencyExecutionScratch::EMPTY;
    assert!(execute_scheduled_local_actions(
        &different_targets,
        0,
        codelet_count,
        0,
        codelet_count,
        0,
        0,
        32,
        &names,
        &mut rejected,
        &mut rejected_scratch,
    )
    .expect("a mismatched branch write set falls back")
    .is_none());
    assert_eq!(rejected.slots[0][2].value, 0);
}
