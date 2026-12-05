use super::super::dependency_scheduler::{
    BindingIdentity, DependencyNode, ReferenceIdentityTable, VersionedBinding,
    build_dependency_waves, complete_dependency_node, complete_dependency_ready_wave,
    initialize_dependency_ready_queue, take_dependency_ready_wave,
};
use super::*;

fn node(reads: &[u32], writes: &[u32]) -> DependencyNode {
    let mut result = DependencyNode::EMPTY;
    result.read_count = reads.len() as u32;
    result.reads[..reads.len()].copy_from_slice(reads);
    result.write_count = writes.len() as u32;
    result.writes[..writes.len()].copy_from_slice(writes);
    result
}

fn identity(slot: u32, version: u32) -> VersionedBinding {
    VersionedBinding {
        binding: BindingIdentity {
            frame_depth: 0,
            storage_kind: 2,
            slot_index: slot,
        },
        version,
    }
}

fn schedule(
    nodes: &[DependencyNode],
    identities: &[VersionedBinding],
    known_channels: &[u32],
    initially_fulfilled: &[u32],
    order: &mut [u32],
    wave_offsets: &mut [u32],
    edge_matrix: &mut [u8],
    pending: &mut [u32],
    scheduled: &mut [bool],
) -> Result<usize, u32> {
    build_dependency_waves(
        nodes,
        identities,
        known_channels,
        initially_fulfilled,
        order,
        wave_offsets,
        edge_matrix,
        pending,
        scheduled,
    )
}

#[test]
fn dense_reference_ids_follow_frame_slot_and_version_identity() {
    let mut entries = [VersionedBinding::default(); 4];
    let mut identities = ReferenceIdentityTable::new(&mut entries);
    let local_v0 = VersionedBinding {
        binding: BindingIdentity {
            frame_depth: 0,
            storage_kind: 2,
            slot_index: 7,
        },
        version: 0,
    };
    let local_v1 = VersionedBinding {
        version: 1,
        ..local_v0
    };
    let callee_same_slot = VersionedBinding {
        binding: BindingIdentity {
            frame_depth: 1,
            ..local_v0.binding
        },
        ..local_v0
    };

    let v0 = identities.intern(local_v0).expect("first identity");
    assert_eq!(identities.intern(local_v0), Ok(v0));
    let v1 = identities.intern(local_v1).expect("new version");
    let callee = identities
        .intern(callee_same_slot)
        .expect("callee frame has a distinct binding");
    assert_eq!((v0, v1, callee), (1, 2, 3));
    assert_eq!(identities.resolve(v1), Some(local_v1));
    assert_eq!(identities.resolve(0), None);
    assert_eq!(identities.len(), 3);
}

#[test]
fn producer_dependencies_form_ready_waves_and_preserve_results() {
    // x = a + 1; y = b + 2; z = x * y. The first two operations have no
    // dependency on each other, while z must wait for both results.
    let nodes = [node(&[1], &[3]), node(&[4], &[6]), node(&[3, 6], &[8])];
    let identities = [
        identity(1, 0),
        identity(2, 0),
        identity(2, 1),
        identity(3, 0),
        identity(4, 0),
        identity(4, 1),
        identity(5, 0),
        identity(5, 1),
    ];
    let mut order = [u32::MAX; 3];
    let mut wave_offsets = [u32::MAX; 4];
    let mut edges = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];
    let wave_count = schedule(
        &nodes,
        &identities,
        &[],
        &[1, 2, 4, 5, 7],
        &mut order,
        &mut wave_offsets,
        &mut edges,
        &mut pending,
        &mut scheduled,
    )
    .expect("acyclic graph");
    assert_eq!(wave_count, 2);
    assert_eq!(&order, &[0, 1, 2]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 2, 3]);

    let mut sequential = [0i32; 6];
    sequential[1] = 4;
    sequential[3] = 7;
    sequential[2] = sequential[1] + 1;
    sequential[4] = sequential[3] + 2;
    sequential[5] = sequential[2] * sequential[4];

    let mut scheduled_values = [0i32; 6];
    scheduled_values[1] = 4;
    scheduled_values[3] = 7;
    for wave in 0..wave_count {
        let start = wave_offsets[wave] as usize;
        let end = wave_offsets[wave + 1] as usize;
        for node_index in &order[start..end] {
            match *node_index {
                0 => scheduled_values[2] = scheduled_values[1] + 1,
                1 => scheduled_values[4] = scheduled_values[3] + 2,
                2 => scheduled_values[5] = scheduled_values[2] * scheduled_values[4],
                _ => unreachable!(),
            }
        }
    }
    assert_eq!(scheduled_values, sequential);
}

#[test]
fn ready_queue_releases_successors_only_after_wave_completion() {
    let edges = [
        0, 0, 1, 0, // node 0 -> node 2
        0, 0, 1, 0, // node 1 -> node 2
        0, 0, 0, 1, // node 2 -> node 3
        0, 0, 0, 0,
    ];
    let mut pending = [u32::MAX; 4];
    let mut scheduled = [true; 4];
    let mut ready = [u32::MAX; 4];

    initialize_dependency_ready_queue(4, &edges, &mut pending, &mut scheduled)
        .expect("initialize graph indegrees");
    assert_eq!(pending, [0, 0, 2, 1]);
    assert_eq!(
        take_dependency_ready_wave(4, &pending, &mut scheduled, &mut ready),
        Ok(2)
    );
    assert_eq!(&ready[..2], &[0, 1]);
    assert_eq!(
        take_dependency_ready_wave(4, &pending, &mut scheduled, &mut ready),
        Ok(0),
        "in-flight actions do not release their dependents"
    );

    complete_dependency_ready_wave(4, &edges, &mut pending, &scheduled, &ready[..2])
        .expect("complete the first worker wave");
    assert_eq!(pending, [0, 0, 0, 1]);
    assert_eq!(
        take_dependency_ready_wave(4, &pending, &mut scheduled, &mut ready),
        Ok(1)
    );
    assert_eq!(ready[0], 2);
    complete_dependency_ready_wave(4, &edges, &mut pending, &scheduled, &ready[..1])
        .expect("complete the second worker wave");
    assert_eq!(pending, [0, 0, 0, 0]);
    assert_eq!(
        take_dependency_ready_wave(4, &pending, &mut scheduled, &mut ready),
        Ok(1)
    );
    assert_eq!(ready[0], 3);
}

#[test]
fn individual_completion_releases_successors_while_siblings_remain_in_flight() {
    let edges = [
        0, 0, 1, // node 0 -> node 2
        0, 0, 0, // node 1 is independent
        0, 0, 0,
    ];
    let mut pending = [u32::MAX; 3];
    let mut scheduled = [false; 3];
    let mut completed = [false; 3];
    let mut ready = [u32::MAX; 3];
    initialize_dependency_ready_queue(3, &edges, &mut pending, &mut scheduled)
        .expect("initialize graph indegrees");

    assert_eq!(
        take_dependency_ready_wave(3, &pending, &mut scheduled, &mut ready),
        Ok(2)
    );
    assert_eq!(&ready[..2], &[0, 1]);

    complete_dependency_node(3, &edges, &mut pending, &scheduled, &mut completed, 0)
        .expect("the first action completes independently");
    assert!(completed[0]);
    assert!(!completed[1], "the independent sibling remains in flight");
    assert_eq!(pending, [0, 0, 0]);
    assert_eq!(
        take_dependency_ready_wave(3, &pending, &mut scheduled, &mut ready),
        Ok(1)
    );
    assert_eq!(ready[0], 2);

    complete_dependency_node(3, &edges, &mut pending, &scheduled, &mut completed, 2)
        .expect("the successor can complete before the unrelated sibling");
    complete_dependency_node(3, &edges, &mut pending, &scheduled, &mut completed, 1)
        .expect("the unrelated sibling completes later");
    assert!(completed.into_iter().all(|done| done));
    assert_eq!(
        complete_dependency_node(3, &edges, &mut pending, &scheduled, &mut completed, 0,),
        Err(ERROR_MALFORMED_PROGRAM),
        "duplicate completion must not release successors twice"
    );
}

#[test]
fn shared_effect_channels_order_nodes_while_unrelated_work_remains_ready() {
    let mut nodes = [node(&[], &[1]), node(&[], &[2]), node(&[], &[3])];
    let identities = [identity(1, 0), identity(2, 0), identity(3, 0)];
    nodes[0].channel_count = 1;
    nodes[0].channels[0] = 9;
    nodes[2].channel_count = 1;
    nodes[2].channels[0] = 9;
    let mut order = [u32::MAX; 3];
    let mut wave_offsets = [u32::MAX; 4];
    let mut edges = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];

    let wave_count = schedule(
        &nodes,
        &identities,
        &[9],
        &[],
        &mut order,
        &mut wave_offsets,
        &mut edges,
        &mut pending,
        &mut scheduled,
    )
    .expect("acyclic channel graph");
    assert_eq!(wave_count, 2);
    assert_eq!(&order, &[0, 1, 2]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 2, 3]);

    assert_eq!(
        schedule(
            &nodes,
            &identities,
            &[],
            &[],
            &mut order,
            &mut wave_offsets,
            &mut edges,
            &mut pending,
            &mut scheduled,
        ),
        Err(ERROR_MALFORMED_PROGRAM),
        "unregistered effect channels must not silently become distinct"
    );
}

#[test]
fn opaque_nodes_are_source_order_barriers() {
    let mut nodes = [node(&[], &[1]), node(&[], &[2]), node(&[], &[3])];
    let identities = [identity(1, 0), identity(2, 0), identity(3, 0)];
    nodes[1].opaque = true;
    let mut order = [u32::MAX; 3];
    let mut wave_offsets = [u32::MAX; 4];
    let mut edges = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];

    let wave_count = schedule(
        &nodes,
        &identities,
        &[],
        &[],
        &mut order,
        &mut wave_offsets,
        &mut edges,
        &mut pending,
        &mut scheduled,
    )
    .expect("acyclic opaque graph");
    assert_eq!(wave_count, 3);
    assert_eq!(&order, &[0, 1, 2]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 1, 2, 3]);
}

#[test]
fn duplicate_writers_unfulfilled_reads_and_cycles_are_rejected() {
    let mut order = [u32::MAX; 2];
    let mut wave_offsets = [u32::MAX; 3];
    let mut edges = [0; 4];
    let mut pending = [0; 2];
    let mut scheduled = [false; 2];

    let duplicate_writers = [node(&[], &[1]), node(&[], &[1])];
    let duplicate_identity = [identity(1, 0)];
    assert_eq!(
        schedule(
            &duplicate_writers,
            &duplicate_identity,
            &[],
            &[],
            &mut order,
            &mut wave_offsets,
            &mut edges,
            &mut pending,
            &mut scheduled,
        ),
        Err(ERROR_MALFORMED_PROGRAM)
    );

    let unfulfilled = [node(&[8], &[1])];
    let unfulfilled_identities = [identity(1, 0), identity(8, 0)];
    assert_eq!(
        schedule(
            &unfulfilled,
            &unfulfilled_identities,
            &[],
            &[],
            &mut order[..1],
            &mut wave_offsets[..2],
            &mut edges[..1],
            &mut pending[..1],
            &mut scheduled[..1],
        ),
        Err(ERROR_MALFORMED_PROGRAM)
    );

    let cycle = [node(&[2], &[1]), node(&[1], &[2])];
    let cycle_identities = [identity(1, 0), identity(2, 0)];
    assert_eq!(
        schedule(
            &cycle,
            &cycle_identities,
            &[],
            &[],
            &mut order,
            &mut wave_offsets,
            &mut edges,
            &mut pending,
            &mut scheduled,
        ),
        Err(ERROR_MALFORMED_PROGRAM)
    );
}

#[test]
fn old_version_readers_run_together_before_the_next_physical_write() {
    let nodes = [node(&[1], &[2]), node(&[], &[3]), node(&[1], &[4])];
    let identities = [
        identity(1, 0),
        identity(2, 0),
        identity(1, 1),
        identity(3, 0),
    ];
    let mut order = [u32::MAX; 3];
    let mut wave_offsets = [u32::MAX; 4];
    let mut edges = [0; 9];
    let mut pending = [0; 3];
    let mut scheduled = [false; 3];

    let wave_count = schedule(
        &nodes,
        &identities,
        &[],
        &[1],
        &mut order,
        &mut wave_offsets,
        &mut edges,
        &mut pending,
        &mut scheduled,
    )
    .expect("WAR edges preserve the old version");
    assert_eq!(wave_count, 2);
    assert_eq!(&order, &[0, 2, 1]);
    assert_eq!(&wave_offsets[..=wave_count], &[0, 2, 3]);
}
