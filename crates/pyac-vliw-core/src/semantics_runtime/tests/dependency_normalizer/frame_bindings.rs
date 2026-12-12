//! Frame binding collection and typed-binding rejection: which slots and arguments a dependency graph sees, and why a mismatched typed binding falls back to sequential execution.

use super::*;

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
        super::super::super::dependency_scheduler::BINDING_ARGUMENT
    );
    assert_eq!(bindings[0].value_kind, VALUE_UNSIGNED);
    assert!(!bindings[0].writable);
    assert_eq!(bindings[1].identity.slot_index, 4);
    assert_eq!(bindings[1].value_kind, VALUE_UNSIGNED);
    assert!(!bindings[1].writable, "permanent local is read-only");
    assert_eq!(bindings[2].identity.storage_kind, BINDING_VECTOR_LOCAL);
    assert_eq!(bindings[2].value_kind, VALUE_VECTOR_FLOAT32);
    assert!(bindings[2].writable);
}

#[test]
fn mismatched_typed_case_binding_is_rejected_before_dependency_dispatch() {
    const SOURCE_NAME: u32 = 0x4930;
    const OUTPUT_NAME: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            SOURCE_NAME,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT_NAME,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 10, 12],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[SOURCE_NAME, OUTPUT_NAME]);
    let bindings = [
        NamedDependencyBinding {
            name_offset: 0,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: super::super::super::dependency_scheduler::BINDING_ARGUMENT,
                slot_index: 0,
            },
            value_kind: VALUE_BOOLEAN,
            writable: false,
        },
        NamedDependencyBinding {
            name_offset: 1,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 2,
            },
            value_kind: VALUE_UNSIGNED,
            writable: true,
        },
    ];
    let mut nodes = [DependencyNode::EMPTY; 1];
    let mut identities = [VersionedBinding::default(); MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut initially_fulfilled = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1];
    let mut versions = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        1,
        0,
        1,
        0,
        &names,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("typed mismatch is a sequential fallback, not a graph error")
    .expect("the action shape is structurally normalizable");

    assert_eq!(shape.node_count, 1);
    assert!(
        nodes[0].opaque,
        "mismatched number input must not be scheduled"
    );
}

#[test]
fn mismatched_typed_destination_binding_is_rejected_before_dependency_dispatch() {
    const SOURCE_NAME: u32 = 0x4930;
    const OUTPUT_NAME: u32 = 0x4ac6;
    let mut words = std::vec::Vec::new();
    append_sentence(
        &mut words,
        &[
            NUMBER_QUOTE,
            3,
            ACCUSATIVE,
            NUMBER_TYPE,
            NAME_TYPE,
            SOURCE_NAME,
            SOURCE,
            NUMBER_TYPE,
            NAME_TYPE,
            OUTPUT_NAME,
            DESTINATION,
            PLUS,
            DEONTIC,
        ],
        &[2, 6, 10, 12],
    );
    let mut names = [0; MAX_PROGRAMLET_SYMBOL_WORDS];
    names[..2].copy_from_slice(&[SOURCE_NAME, OUTPUT_NAME]);
    let bindings = [
        NamedDependencyBinding {
            name_offset: 0,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: super::super::super::dependency_scheduler::BINDING_ARGUMENT,
                slot_index: 0,
            },
            value_kind: VALUE_UNSIGNED,
            writable: false,
        },
        NamedDependencyBinding {
            name_offset: 1,
            name_length: 1,
            identity: BindingIdentity {
                frame_depth: 0,
                storage_kind: BINDING_NUMERIC_LOCAL,
                slot_index: 2,
            },
            value_kind: VALUE_BOOLEAN,
            writable: true,
        },
    ];
    let mut nodes = [DependencyNode::EMPTY; 1];
    let mut identities = [VersionedBinding::default(); MAX_DEPENDENCY_PROGRAMLET_IDENTITIES];
    let mut initially_fulfilled = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS + 1];
    let mut versions = [0; MAX_DEPENDENCY_PROGRAMLET_BINDINGS];
    let shape = normalize_programlet_dependency_nodes(
        &words,
        0,
        1,
        0,
        1,
        0,
        &names,
        &bindings,
        &mut nodes,
        &mut identities,
        &mut initially_fulfilled,
        &mut versions,
    )
    .expect("typed destination mismatch is a sequential fallback, not a graph error")
    .expect("the action shape is structurally normalizable");

    assert_eq!(shape.node_count, 1);
    assert!(
        nodes[0].opaque,
        "mismatched number destination must not be scheduled"
    );
}
