//! Perlative channel bindings: actions routed through the same channel are ordered together, and conditional arms keep channel routes out of value reads.

use super::*;

/// A logical **channel**, Pyac compound `dwac hl6n` (OEWN
/// `n:06271913-n`, "a means of communication or access"), uses the Perlative
/// case `lwah` because the effects pass through that shared route.
#[test]
fn perlative_channel_bindings_order_only_actions_using_the_same_route() {
    const OUTPUT_A: u32 = 0x4930;
    const OUTPUT_B: u32 = 0x4ac6;
    const OUTPUT_C: u32 = 0x6844;
    const CHANNEL_A: u32 = 0x5c60;
    const CHANNEL_B: u32 = 0xa8a0;

    fn append_channel_action(words: &mut std::vec::Vec<u32>, channel: u32, output: u32) {
        append_sentence(
            words,
            &[
                NUMBER_QUOTE,
                1,
                ACCUSATIVE,
                NAME_TYPE,
                channel,
                PERLATIVE,
                NUMBER_TYPE,
                NAME_TYPE,
                output,
                DESTINATION,
                PLUS,
                DEONTIC,
            ],
            &[2, 5, 9, 11],
        );
    }

    let mut words = std::vec::Vec::new();
    append_channel_action(&mut words, CHANNEL_A, OUTPUT_A);
    append_channel_action(&mut words, CHANNEL_B, OUTPUT_B);
    append_channel_action(&mut words, CHANNEL_A, OUTPUT_C);

    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..5].copy_from_slice(&[OUTPUT_A, OUTPUT_B, OUTPUT_C, CHANNEL_A, CHANNEL_B]);
    let mut bindings = [NamedDependencyBinding::default(); 5];
    for (index, slot) in [2, 7, 9].into_iter().enumerate() {
        bindings[index] = NamedDependencyBinding {
            name_offset: index as u32,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: slot,
            },
            value_kind: 0,
            writable: true,
        };
    }
    for (index, slot) in [(3, 0), (4, 1)] {
        bindings[index] = NamedDependencyBinding {
            name_offset: index as u32,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: super::super::super::dependency_scheduler::BINDING_ARGUMENT,
                slot_index: slot,
            },
            value_kind: 0,
            writable: false,
        };
    }

    let mut nodes = [DependencyNode::EMPTY; 3];
    let mut identities = [VersionedBinding::default(); MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut initially_fulfilled = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1];
    let mut versions = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        3,
        0,
        3,
        0,
        &names,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("the sentence effects parse")
    .expect("the bounded channel-action region fits");

    assert!(nodes[..3].iter().all(|node| !node.opaque));
    assert!(nodes[..3].iter().all(|node| {
        let channel = node.channels[0];
        !node.reads[..node.read_count as usize].contains(&channel)
    }));
    assert_eq!(nodes[0].channel_count, 1);
    assert_eq!(nodes[1].channel_count, 1);
    assert_eq!(nodes[2].channels[0], nodes[0].channels[0]);
    assert_ne!(nodes[1].channels[0], nodes[0].channels[0]);

    let mut order = [0; 3];
    let mut wave_offsets = [0; 4];
    let mut edge_matrix = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];
    let wave_count = build_dependency_waves(
        &nodes,
        &identities[..shape.identity_count],
        &initially_fulfilled[..shape.initially_fulfilled_count],
        &initially_fulfilled[..shape.initially_fulfilled_count],
        &mut order,
        &mut wave_offsets,
        &mut edge_matrix,
        &mut pending,
        &mut scheduled,
    )
    .expect("shared Perlative route orders its actions");

    assert_eq!(wave_count, 2);
    assert_eq!(&order, &[0, 1, 2]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 2, 3]);

    fn channel_frame() -> ProgramletStack {
        let mut frames = initial_numeric_frame();
        frames.slots[0][9] = NumericLocalSlot {
            name_offset: 2,
            name_length: 1,
            kind: 1,
            value_kind: VALUE_UNSIGNED,
            ..NumericLocalSlot::EMPTY
        };
        frames.controls[0].argument_count = 2;
        frames.arguments[0] = ProgramletArgument {
            name_offset: 3,
            name_length: 1,
            value_kind: VALUE_UNSIGNED,
            ..ProgramletArgument::EMPTY
        };
        frames.arguments[1] = ProgramletArgument {
            name_offset: 4,
            name_length: 1,
            value_kind: VALUE_UNSIGNED,
            ..ProgramletArgument::EMPTY
        };
        frames
    }

    let mut sequential = channel_frame();
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &names, &mut sequential);
    }
    let mut scheduled = channel_frame();
    let mut execution_scratch = DependencyExecutionScratch::EMPTY;
    let executed = execute_scheduled_local_actions(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &names,
        &mut scheduled,
        &mut execution_scratch,
    )
    .expect("scheduled channel actions execute")
    .expect("named Perlative channel actions are schedulable");

    assert_eq!(executed.node_count, 3);
    assert_eq!(&execution_scratch.wave_offsets[..3], &[0, 2, 3]);
    for slot in [2, 7, 9] {
        assert_eq!(
            scheduled.slots[0][slot].value,
            sequential.slots[0][slot].value
        );
    }

    let mut unresolved_frames = channel_frame();
    unresolved_frames.controls[0].argument_count = 0;
    let mut unresolved_scratch = DependencyExecutionScratch::EMPTY;
    let unresolved = execute_scheduled_local_actions(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &names,
        &mut unresolved_frames,
        &mut unresolved_scratch,
    )
    .expect("unresolved channel declines dependency scheduling");
    assert!(unresolved.is_none());
}

#[test]
fn conditional_arms_keep_perlative_channels_out_of_value_reads() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    const ROUTE: u32 = 0x5c60;

    let tokens = [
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
        NAME_TYPE,
        ROUTE,
        PERLATIVE,
        PLUS,
        DEONTIC,
        NUMBER_QUOTE,
        2,
        ACCUSATIVE,
        NUMBER_TYPE,
        NAME_TYPE,
        X,
        DESTINATION,
        NAME_TYPE,
        ROUTE,
        PERLATIVE,
        SUBTRACT,
        DEONTIC,
    ];
    let boundaries = tokens
        .iter()
        .enumerate()
        .filter_map(|(index, token)| {
            matches!(
                *token,
                ACCUSATIVE | SOURCE | DESTINATION | PERLATIVE | CONDITIONAL | DEONTIC
            )
            .then_some(index)
        })
        .collect::<std::vec::Vec<_>>();
    let mut words = std::vec::Vec::new();
    for (chunk_index, chunk) in tokens.chunks(CODELET_WORDS - 1).enumerate() {
        let final_codelet = chunk_index + 1 == tokens.len().div_ceil(CODELET_WORDS - 1);
        let offset = chunk_index * (CODELET_WORDS - 1);
        let mut codelet = [0; CODELET_WORDS];
        codelet[0] = u32::from(final_codelet);
        codelet[1..chunk.len() + 1].copy_from_slice(chunk);
        for slot in 0..chunk.len() {
            if boundaries.contains(&(offset + slot)) == final_codelet {
                codelet[0] |= 1 << (slot + 1);
            }
        }
        words.extend(codelet);
    }

    let codelet_count = words.len() / CODELET_WORDS;
    let (token_count, _) = collect_sentence_at(&words, codelet_count, 0, codelet_count, 0)
        .expect("conditional sentence boundaries");
    let view = SentenceView::new(&words, 0, token_count);
    let mut sentence = ParsedSentence::empty();
    assert_eq!(
        parse_programlet_dependency_sentence(&view, &mut sentence),
        0
    );
    let mut effects = super::super::super::programlet_effects::SentenceEffects::EMPTY;
    assert_eq!(
        super::super::super::programlet_effects::derive_sentence_effects(
            &sentence,
            &view,
            &mut effects,
        ),
        0
    );
    assert!(!effects.opaque);
    let channel = effects.references[..effects.reference_count]
        .iter()
        .find(|effect| effect.case_role == PERLATIVE)
        .expect("conditional branch route effect");
    assert_eq!(
        channel.access,
        super::super::super::programlet_effects::REFERENCE_CHANNEL
    );
    assert!(effects.references[..effects.reference_count]
        .iter()
        .all(|effect| !(effect.name.length == 1
            && view.token_unchecked(effect.name.start) == ROUTE
            && effect.access == super::super::super::programlet_effects::REFERENCE_READ)));
}
