use super::*;

/// Maximum references one normalized sentence may read or write. The parser
/// already enforces this bound on grammatical fields.
pub const MAX_DEPENDENCY_NODE_REFERENCES: usize =
    programlet_effects::MAX_SYMBOLIC_REFERENCE_EFFECTS;

pub const BINDING_ARGUMENT: u32 = 1;
pub const BINDING_NUMERIC_LOCAL: u32 = 2;
pub const BINDING_VECTOR_LOCAL: u32 = 3;
pub const BINDING_WORKING_STORAGE: u32 = 4;
pub const BINDING_EXTERNAL_STORAGE: u32 = 5;
pub const BINDING_LOOP_REGISTER: u32 = 6;

/// Physical location of a value in one invocation. `storage_kind` distinguishes
/// scalar locals, vector locals, working storage, and invocation arguments;
/// `frame_depth` distinguishes caller and callee locals with equal slot numbers.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BindingIdentity {
    pub frame_depth: u32,
    pub storage_kind: u32,
    pub slot_index: u32,
}

/// One immutable value version produced by a frame binding.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VersionedBinding {
    pub binding: BindingIdentity,
    pub version: u32,
}

/// Dense, invocation-local ids for structural binding/version pairs. The
/// caller supplies the table storage; ids are deterministic by first use and
/// independent of addresses or source-name spans.
pub struct ReferenceIdentityTable<'a> {
    entries: &'a mut [VersionedBinding],
    len: usize,
}

impl<'a> ReferenceIdentityTable<'a> {
    pub const fn new(entries: &'a mut [VersionedBinding]) -> Self {
        Self { entries, len: 0 }
    }

    /// Return the existing id or intern this structural identity. Zero is
    /// reserved as the invalid id used by empty scheduler fields.
    pub fn intern(&mut self, identity: VersionedBinding) -> Result<u32, u32> {
        if !valid_binding(identity.binding) {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        let mut index = 0;
        while index < self.len {
            if self.entries[index] == identity {
                return Ok(index as u32 + 1);
            }
            index += 1;
        }
        if self.len == self.entries.len() || self.len >= u32::MAX as usize {
            return Err(ERROR_FRAME_CAPACITY);
        }
        self.entries[self.len] = identity;
        self.len += 1;
        Ok(self.len as u32)
    }

    pub fn resolve(&self, id: u32) -> Option<VersionedBinding> {
        let index = id.checked_sub(1)? as usize;
        self.entries
            .get(index)
            .copied()
            .filter(|_| index < self.len)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn entries(&self) -> &[VersionedBinding] {
        &self.entries[..self.len]
    }
}

/// One normalized execution unit. Reference ids identify a particular SSA
/// version; physical-slot reuse is represented separately as an effect
/// channel so it remains ordered without creating a false WAW conflict.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DependencyNode {
    pub reads: [u32; MAX_DEPENDENCY_NODE_REFERENCES],
    pub read_count: u32,
    pub writes: [u32; MAX_DEPENDENCY_NODE_REFERENCES],
    pub write_count: u32,
    pub channels: [u32; MAX_DEPENDENCY_NODE_REFERENCES],
    pub channel_count: u32,
    /// An opaque sentence is a source-order barrier against every unit in the
    /// dependency region. It may still carry known references for diagnostics.
    pub opaque: bool,
}

impl DependencyNode {
    pub const EMPTY: Self = Self {
        reads: [0; MAX_DEPENDENCY_NODE_REFERENCES],
        read_count: 0,
        writes: [0; MAX_DEPENDENCY_NODE_REFERENCES],
        write_count: 0,
        channels: [0; MAX_DEPENDENCY_NODE_REFERENCES],
        channel_count: 0,
        opaque: false,
    };
}

/// Construct stable execution waves for a set of normalized sentences.
///
/// `order` receives sentence indices grouped by ready wave. `wave_offsets`
/// receives `wave_count + 1` boundaries, with the final boundary equal to the
/// sentence count. `edge_matrix` is caller-owned N×N scratch, and `pending`
/// and `scheduled` are N-element scratch arrays. The single scheduler thread
/// claims a complete ready wave before workers execute it; workers synchronize
/// at the wave boundary before the next wave is admitted.
///
/// Every read must be either initially fulfilled or written exactly once in
/// this graph. Multiple reads of a version are allowed. A duplicated write id
/// is a malformed normalized graph: mutable source slots must receive distinct
/// version ids, with their shared physical slot represented by a channel.
pub fn build_dependency_waves(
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
    let node_count = nodes.len();
    let Some(edge_words) = node_count.checked_mul(node_count) else {
        return Err(ERROR_FRAME_CAPACITY);
    };
    if order.len() < node_count
        || wave_offsets.len() < node_count.saturating_add(1)
        || edge_matrix.len() < edge_words
        || pending.len() < node_count
        || scheduled.len() < node_count
        || node_count > u32::MAX as usize
    {
        return Err(ERROR_FRAME_CAPACITY);
    }
    edge_matrix[..edge_words].fill(0);
    pending[..node_count].fill(0);
    scheduled[..node_count].fill(false);
    wave_offsets[0] = 0;
    if nodes.iter().any(|node| {
        node.read_count as usize > MAX_DEPENDENCY_NODE_REFERENCES
            || node.write_count as usize > MAX_DEPENDENCY_NODE_REFERENCES
            || node.channel_count as usize > MAX_DEPENDENCY_NODE_REFERENCES
    }) {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let mut identity_index = 0;
    while identity_index < identities.len() {
        let identity = identities[identity_index];
        if !valid_binding(identity.binding) {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        let mut prior = 0;
        while prior < identity_index {
            if identities[prior] == identity {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            prior += 1;
        }
        identity_index += 1;
    }
    for reference in initially_fulfilled {
        if identity_for(identities, *reference).is_none() {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
    }
    if node_count == 0 {
        return Ok(0);
    }

    let mut node_index = 0;
    while node_index < node_count {
        let node = nodes[node_index];
        let mut write_index = 0;
        while write_index < node.write_count as usize {
            let reference = node.writes[write_index];
            let Some(identity) = identity_for(identities, reference) else {
                return Err(ERROR_MALFORMED_PROGRAM);
            };
            if contains_reference(initially_fulfilled, reference) {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            if identity.version > 0 {
                let predecessor = identities.iter().position(|candidate| {
                    candidate.binding == identity.binding
                        && candidate.version == identity.version - 1
                });
                let Some(predecessor_id) = predecessor.map(|index| index as u32 + 1) else {
                    return Err(ERROR_MALFORMED_PROGRAM);
                };
                let predecessor_fulfilled = contains_reference(initially_fulfilled, predecessor_id);
                let predecessor_written = nodes.iter().any(|candidate| {
                    candidate.writes[..candidate.write_count as usize].contains(&predecessor_id)
                });
                if !predecessor_fulfilled && !predecessor_written {
                    return Err(ERROR_MALFORMED_PROGRAM);
                }
            }
            let mut earlier_node = 0;
            while earlier_node <= node_index {
                let earlier = nodes[earlier_node];
                let earlier_write_count = if earlier_node == node_index {
                    write_index
                } else {
                    earlier.write_count as usize
                };
                let mut earlier_write = 0;
                while earlier_write < earlier_write_count {
                    if earlier.writes[earlier_write] == reference {
                        return Err(ERROR_MALFORMED_PROGRAM);
                    }
                    let earlier_reference = earlier.writes[earlier_write];
                    let Some(earlier_identity) = identity_for(identities, earlier_reference) else {
                        return Err(ERROR_MALFORMED_PROGRAM);
                    };
                    if earlier_identity.binding == identity.binding {
                        if earlier_identity.version == identity.version {
                            return Err(ERROR_MALFORMED_PROGRAM);
                        }
                        let (producer, consumer) = if earlier_identity.version < identity.version {
                            (earlier_node, node_index)
                        } else {
                            (node_index, earlier_node)
                        };
                        add_edge(edge_matrix, node_count, producer, consumer, pending)?;
                    }
                    earlier_write += 1;
                }
                earlier_node += 1;
            }
            write_index += 1;
        }

        let mut read_index = 0;
        while read_index < node.read_count as usize {
            let reference = node.reads[read_index];
            let Some(identity) = identity_for(identities, reference) else {
                return Err(ERROR_MALFORMED_PROGRAM);
            };
            if !contains_reference(initially_fulfilled, reference)
                && !read_has_prior_duplicate(node, read_index, reference)
            {
                let mut producer = None;
                let mut candidate = 0;
                while candidate < node_count {
                    let candidate_node = nodes[candidate];
                    let mut candidate_write = 0;
                    while candidate_write < candidate_node.write_count as usize {
                        if candidate_node.writes[candidate_write] == reference {
                            producer = Some(candidate);
                            break;
                        }
                        candidate_write += 1;
                    }
                    if producer.is_some() {
                        break;
                    }
                    candidate += 1;
                }
                let Some(producer) = producer else {
                    return Err(ERROR_MALFORMED_PROGRAM);
                };
                if producer == node_index {
                    return Err(ERROR_MALFORMED_PROGRAM);
                }
                add_edge(edge_matrix, node_count, producer, node_index, pending)?;
            }

            // A later physical write must wait for every reader of the old
            // version, preserving WAR semantics while allowing those readers
            // to occupy the same ready wave.
            let next_version = identity.version.checked_add(1);
            if let Some(next_version) = next_version {
                let mut writer_node = 0;
                while writer_node < node_count {
                    let writer = nodes[writer_node];
                    let mut writer_index = 0;
                    while writer_index < writer.write_count as usize {
                        if let Some(writer_identity) =
                            identity_for(identities, writer.writes[writer_index])
                            && writer_identity.binding == identity.binding
                            && writer_identity.version == next_version
                            && writer_node != node_index
                        {
                            add_edge(edge_matrix, node_count, node_index, writer_node, pending)?;
                        }
                        writer_index += 1;
                    }
                    writer_node += 1;
                }
            }
            read_index += 1;
        }

        let mut channel_index = 0;
        while channel_index < node.channel_count as usize {
            let channel = node.channels[channel_index];
            if channel == 0 || !known_channels.contains(&channel) {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            if !has_prior_duplicate_channel(node, channel_index, channel) {
                let mut previous = node_index;
                while previous > 0 {
                    previous -= 1;
                    if node_has_channel(&nodes[previous], channel) {
                        add_edge(edge_matrix, node_count, previous, node_index, pending)?;
                        break;
                    }
                }
            }
            channel_index += 1;
        }

        if node.opaque {
            let mut previous = 0;
            while previous < node_index {
                add_edge(edge_matrix, node_count, previous, node_index, pending)?;
                previous += 1;
            }
            let mut next = node_index + 1;
            while next < node_count {
                add_edge(edge_matrix, node_count, node_index, next, pending)?;
                next += 1;
            }
        }
        node_index += 1;
    }

    // Validate the dependency graph before any caller can mutate its frame.
    let mut completed = 0usize;
    let mut wave_count = 0usize;
    while completed < node_count {
        let wave_start = completed;
        let ready_count = take_dependency_ready_wave(
            node_count,
            pending,
            scheduled,
            &mut order[completed..node_count],
        )?;
        if ready_count == 0 {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        completed += ready_count;
        wave_count += 1;
        wave_offsets[wave_count] = completed as u32;
        complete_dependency_ready_wave(
            node_count,
            edge_matrix,
            pending,
            scheduled,
            &order[wave_start..completed],
        )?;
    }

    Ok(wave_count)
}

/// Initialize pending-read counts from a validated edge matrix for incremental
/// ready-wave execution. A set bit at `source * node_count + target` means the
/// target waits for the source to complete.
pub fn initialize_dependency_ready_queue(
    node_count: usize,
    edge_matrix: &[u8],
    pending: &mut [u32],
    scheduled: &mut [bool],
) -> Result<(), u32> {
    let Some(edge_words) = node_count.checked_mul(node_count) else {
        return Err(ERROR_FRAME_CAPACITY);
    };
    if edge_matrix.len() < edge_words || pending.len() < node_count || scheduled.len() < node_count
    {
        return Err(ERROR_FRAME_CAPACITY);
    }
    pending[..node_count].fill(0);
    scheduled[..node_count].fill(false);
    let mut source = 0usize;
    while source < node_count {
        let mut target = 0usize;
        while target < node_count {
            let edge = edge_matrix[source * node_count + target];
            if edge > 1 || (edge != 0 && source == target) {
                return Err(ERROR_MALFORMED_PROGRAM);
            }
            if edge != 0 {
                pending[target] = pending[target].checked_add(1).ok_or(ERROR_FRAME_CAPACITY)?;
            }
            target += 1;
        }
        source += 1;
    }
    Ok(())
}

/// Atomically reserve every node that is ready now. The caller dispatches the
/// returned wave and calls [`complete_dependency_ready_wave`] only after the
/// worker has completed and results have been accepted.
pub fn take_dependency_ready_wave(
    node_count: usize,
    pending: &[u32],
    scheduled: &mut [bool],
    ready: &mut [u32],
) -> Result<usize, u32> {
    if pending.len() < node_count || scheduled.len() < node_count {
        return Err(ERROR_FRAME_CAPACITY);
    }
    let mut ready_count = 0usize;
    let mut node = 0usize;
    while node < node_count {
        if !scheduled[node] && pending[node] == 0 {
            ready_count += 1;
        }
        node += 1;
    }
    if ready_count > ready.len() {
        return Err(ERROR_FRAME_CAPACITY);
    }
    node = 0;
    let mut ready_index = 0usize;
    while node < node_count {
        if !scheduled[node] && pending[node] == 0 {
            scheduled[node] = true;
            ready[ready_index] = node as u32;
            ready_index += 1;
        }
        node += 1;
    }
    Ok(ready_count)
}

/// Reserve the first currently-ready node for a completion-driven worker.
/// Repeated calls fill the worker's bounded in-flight capacity without
/// withholding a later successor until unrelated ready nodes finish.
pub fn take_dependency_ready_node(
    node_count: usize,
    pending: &[u32],
    scheduled: &mut [bool],
) -> Result<Option<u32>, u32> {
    if pending.len() < node_count || scheduled.len() < node_count {
        return Err(ERROR_FRAME_CAPACITY);
    }
    let mut node = 0usize;
    while node < node_count {
        if !scheduled[node] && pending[node] == 0 {
            scheduled[node] = true;
            return Ok(Some(node as u32));
        }
        node += 1;
    }
    Ok(None)
}

/// Release successors after all work in `completed` has finished. Nodes in
/// the same reserved wave cannot depend on one another, so only unscheduled
/// targets have their pending counts decremented.
pub fn complete_dependency_ready_wave(
    node_count: usize,
    edge_matrix: &[u8],
    pending: &mut [u32],
    scheduled: &[bool],
    completed: &[u32],
) -> Result<(), u32> {
    let Some(edge_words) = node_count.checked_mul(node_count) else {
        return Err(ERROR_FRAME_CAPACITY);
    };
    if edge_matrix.len() < edge_words || pending.len() < node_count || scheduled.len() < node_count
    {
        return Err(ERROR_FRAME_CAPACITY);
    }
    for source in completed {
        let source = *source as usize;
        if source >= node_count || !scheduled[source] {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        let mut target = 0usize;
        while target < node_count {
            if edge_matrix[source * node_count + target] != 0 && !scheduled[target] {
                if pending[target] == 0 {
                    return Err(ERROR_MALFORMED_PROGRAM);
                }
                pending[target] -= 1;
            }
            target += 1;
        }
    }
    Ok(())
}

/// Commit one independently completed action to the ready queue. Unlike
/// [`complete_dependency_ready_wave`], this releases that action's successors
/// immediately, even if other previously admitted actions are still running.
/// `completed` rejects premature duplicate completions; the single scheduler
/// thread owns this state and updates it atomically with successor counts.
pub fn complete_dependency_node(
    node_count: usize,
    edge_matrix: &[u8],
    pending: &mut [u32],
    scheduled: &[bool],
    completed: &mut [bool],
    source: u32,
) -> Result<(), u32> {
    let Some(edge_words) = node_count.checked_mul(node_count) else {
        return Err(ERROR_FRAME_CAPACITY);
    };
    if edge_matrix.len() < edge_words
        || pending.len() < node_count
        || scheduled.len() < node_count
        || completed.len() < node_count
    {
        return Err(ERROR_FRAME_CAPACITY);
    }
    let source = source as usize;
    if source >= node_count || !scheduled[source] || completed[source] {
        return Err(ERROR_MALFORMED_PROGRAM);
    }

    // Check the full row before mutating queue state so a malformed edge or
    // underflow cannot partially release successors.
    let mut target = 0usize;
    while target < node_count {
        let edge = edge_matrix[source * node_count + target];
        if edge > 1 || (edge != 0 && (source == target || scheduled[target])) {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        if edge != 0 && pending[target] == 0 {
            return Err(ERROR_MALFORMED_PROGRAM);
        }
        target += 1;
    }

    completed[source] = true;
    target = 0;
    while target < node_count {
        if edge_matrix[source * node_count + target] != 0 {
            pending[target] -= 1;
        }
        target += 1;
    }
    Ok(())
}

fn add_edge(
    edge_matrix: &mut [u8],
    node_count: usize,
    source: usize,
    target: usize,
    pending: &mut [u32],
) -> Result<(), u32> {
    let index = source
        .checked_mul(node_count)
        .and_then(|offset| offset.checked_add(target))
        .ok_or(ERROR_FRAME_CAPACITY)?;
    if edge_matrix[index] == 0 {
        edge_matrix[index] = 1;
        pending[target] = pending[target].checked_add(1).ok_or(ERROR_FRAME_CAPACITY)?;
    }
    Ok(())
}

fn contains_reference(references: &[u32], needle: u32) -> bool {
    references.contains(&needle)
}

fn identity_for(identities: &[VersionedBinding], reference: u32) -> Option<VersionedBinding> {
    identities.get(reference.checked_sub(1)? as usize).copied()
}

fn valid_binding(binding: BindingIdentity) -> bool {
    (binding.frame_depth as usize) < MAX_PROGRAMLET_CALL_DEPTH
        && matches!(
            binding.storage_kind,
            BINDING_ARGUMENT
                | BINDING_NUMERIC_LOCAL
                | BINDING_VECTOR_LOCAL
                | BINDING_WORKING_STORAGE
                | BINDING_EXTERNAL_STORAGE
                | BINDING_LOOP_REGISTER
        )
}

fn read_has_prior_duplicate(node: DependencyNode, index: usize, reference: u32) -> bool {
    let mut prior = 0;
    while prior < index {
        if node.reads[prior] == reference {
            return true;
        }
        prior += 1;
    }
    false
}

fn has_prior_duplicate_channel(node: DependencyNode, index: usize, channel: u32) -> bool {
    let mut prior = 0;
    while prior < index {
        if node.channels[prior] == channel {
            return true;
        }
        prior += 1;
    }
    false
}

fn node_has_channel(node: &DependencyNode, channel: u32) -> bool {
    node.channels[..node.channel_count as usize].contains(&channel)
}
