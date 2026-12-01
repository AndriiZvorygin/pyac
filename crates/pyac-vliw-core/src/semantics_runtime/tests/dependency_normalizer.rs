use super::super::dependency_execution::execute_scheduled_local_actions;
use super::super::dependency_normalizer::{
    NamedDependencyBinding, collect_programlet_dependency_bindings,
    normalize_programlet_dependency_nodes,
};
use super::super::dependency_scheduler::{
    BINDING_NUMERIC_LOCAL, BindingIdentity, DependencyNode, VersionedBinding,
    build_dependency_waves,
};
use super::*;

fn append_sentence(words: &mut std::vec::Vec<u32>, tokens: &[u32], boundaries: &[usize]) {
    let mut codelet = [0u32; CODELET_WORDS];
    codelet[0] = 1;
    codelet[1..tokens.len() + 1].copy_from_slice(tokens);
    for (slot, _) in tokens.iter().enumerate() {
        if boundaries.contains(&slot) {
            codelet[0] |= 1 << (slot + 1);
        }
    }
    words.extend(codelet);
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

#[test]
fn frame_binding_collection_uses_slot_kind_and_mutability() {
    let mut frames = ProgramletStack::EMPTY;
    frames.controls[0].argument_count = 1;
    frames.arguments[0] = ProgramletArgument {
        value: 9,
        value_kind: VALUE_UNSIGNED,
        name_offset: 3,
        name_length: 1,
        ..ProgramletArgument::EMPTY
    };
    frames.slots[0][4] = NumericLocalSlot {
        name_offset: 4,
        name_length: 1,
        kind: 2,
        value_kind: VALUE_UNSIGNED,
        ..NumericLocalSlot::EMPTY
    };
    frames.vector_slots[0] = ProgramletVectorSlot {
        name_offset: 5,
        name_length: 1,
        value_kind: VALUE_VECTOR_FLOAT32,
        length: 8,
        ..ProgramletVectorSlot::EMPTY
    };

    let mut bindings = [NamedDependencyBinding::default(); 3];
    let used = collect_programlet_dependency_bindings(&frames, 0, 0, &mut bindings)
        .expect("frame bindings fit the provided scratch");
    assert_eq!(used, 3);
    assert_eq!(
        bindings[0].identity.storage_kind,
        super::super::dependency_scheduler::BINDING_ARGUMENT
    );
    assert!(!bindings[0].writable);
    assert_eq!(bindings[1].identity.slot_index, 4);
    assert!(!bindings[1].writable, "permanent local is read-only");
    assert_eq!(bindings[2].identity.storage_kind, BINDING_VECTOR_LOCAL);
    assert!(bindings[2].writable);
}

#[test]
fn packet_effects_normalize_to_structural_versions_and_ready_waves() {
    const X: u32 = 0x4930;
    const Y: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            1,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            X,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            2,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 8],
    );
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NAME_TYPE,
            X,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            Y,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 5, 9, 11],
    );
    let mut name_words = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    name_words[0] = X;
    name_words[1] = Y;
    let bindings = [
        NamedDependencyBinding {
            name_offset: 0,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 2,
            },
            writable: true,
        },
        NamedDependencyBinding {
            name_offset: 1,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 7,
            },
            writable: true,
        },
    ];
    let mut nodes = [DependencyNode::EMPTY; 3];
    let mut identities = [VersionedBinding::default(); 8];
    let mut initially_fulfilled = [0; 4];
    let mut versions = [0; 2];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        3,
        0,
        3,
        0,
        &name_words,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("normalization succeeds")
    .expect("well-formed dependency region");
    assert_eq!(shape.node_count, 3);
    assert_eq!(shape.initially_fulfilled_count, 2);
    assert_eq!(versions, [1, 2]);

    let mut order = [u32::MAX; 3];
    let mut wave_offsets = [u32::MAX; 4];
    let mut edges = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];
    let wave_count = build_dependency_waves(
        &nodes,
        &identities[..shape.identity_count],
        &[],
        &initially_fulfilled[..shape.initially_fulfilled_count],
        &mut order,
        &mut wave_offsets,
        &mut edges,
        &mut pending,
        &mut scheduled,
    )
    .expect("normalized references form a DAG");
    assert_eq!(wave_count, 2);
    assert_eq!(&order, &[0, 1, 2]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 2, 3]);

    let mut sequential = initial_numeric_frame();
    for sentence_index in 0..3 {
        execute_action(&words, sentence_index, &name_words, &mut sequential);
    }

    let mut ready_queue = initial_numeric_frame();
    let mut execute_nodes = [DependencyNode::EMPTY; 3];
    let mut execute_identities = [VersionedBinding::default(); 8];
    let mut execute_fulfilled = [0; 4];
    let mut execute_versions = [0; 80];
    let mut execute_order = [u32::MAX; 3];
    let mut execute_wave_offsets = [u32::MAX; 4];
    let mut execute_edges = [0; 9];
    let mut execute_pending = [0; 3];
    let mut execute_scheduled = [false; 3];
    let executed = execute_scheduled_local_actions(
        &words,
        0,
        3,
        0,
        3,
        0,
        0,
        32,
        &name_words,
        &mut ready_queue,
        &mut execute_nodes,
        &mut execute_identities,
        &mut execute_fulfilled,
        &mut execute_versions,
        &mut execute_order,
        &mut execute_wave_offsets,
        &mut execute_edges,
        &mut execute_pending,
        &mut execute_scheduled,
    )
    .expect("scheduled execution succeeds")
    .expect("the scalar region is schedulable");
    assert_eq!(executed.node_count, 3);
    assert_eq!(ready_queue.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(ready_queue.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(sequential.slots[0][2].value, 1);
    assert_eq!(sequential.slots[0][7].value, 4);
}
