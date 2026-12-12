//! Packet effects normalize to structural binding versions and ready dependency waves before execution.

use super::*;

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
            value_kind: 0,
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
            value_kind: 0,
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
    let mut execute_scratch = DependencyExecutionScratch::EMPTY;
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
        &mut execute_scratch,
    )
    .expect("scheduled execution succeeds")
    .expect("the scalar region is schedulable");
    assert_eq!(executed.node_count, 3);
    assert_eq!(ready_queue.slots[0][2].value, sequential.slots[0][2].value);
    assert_eq!(ready_queue.slots[0][7].value, sequential.slots[0][7].value);
    assert_eq!(sequential.slots[0][2].value, 1);
    assert_eq!(sequential.slots[0][7].value, 4);
}
