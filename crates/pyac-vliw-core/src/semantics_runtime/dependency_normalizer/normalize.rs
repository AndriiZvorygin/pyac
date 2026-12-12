use super::super::programlet_effects::{
    REFERENCE_CHANNEL, REFERENCE_READ, REFERENCE_WRITE, SentenceEffects, derive_sentence_effects,
};
use super::*;

/// Convert a bounded, flat sequence of action sentences into structural,
/// versioned dependencies. The names table is only used to resolve source
/// names; scheduled identities use frame depth, storage class, slot, and
/// version. Unknown or unsupported effects make their node opaque, preserving
/// source order around it. `Ok(None)` means the region exceeds this planner's
/// bounds or has a malformed name-to-slot map and should use sequential
/// execution.
#[allow(clippy::too_many_arguments)]
pub fn normalize_programlet_dependency_nodes(
    words: &[impl VliwWord],
    base_codelet: usize,
    codelet_count: usize,
    routine_start: usize,
    routine_end: usize,
    frame_depth: u32,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    bindings: &[NamedDependencyBinding],
    nodes: &mut [DependencyNode],
    identities: &mut [VersionedBinding],
    initially_fulfilled: &mut [u32],
    versions: &mut [u32],
) -> Result<Option<DependencyGraphShape>, u32> {
    if routine_start >= routine_end
        || routine_end > codelet_count
        || frame_depth as usize >= MAX_PROGRAMLET_CALL_DEPTH
    {
        return Ok(None);
    }
    if bindings.len() > versions.len()
        || bindings.len() > initially_fulfilled.len()
        || bindings.len() > identities.len()
        || base_codelet > words.len() / CODELET_WORDS
        || codelet_count > words.len() / CODELET_WORDS - base_codelet
    {
        return Ok(None);
    }

    versions[..bindings.len()].fill(0);
    let mut identity_table = ReferenceIdentityTable::new(identities);
    let mut initially_fulfilled_count = 0usize;
    let mut binding_index = 0usize;
    while binding_index < bindings.len() {
        let binding = bindings[binding_index];
        let name_end = (binding.name_offset as usize)
            .checked_add(binding.name_length as usize)
            .ok_or(ERROR_MALFORMED_UNAVAILABLE)?;
        if binding.name_length == 0 || name_end > names.len() {
            return Ok(None);
        }
        let reference = match identity_table.intern(VersionedBinding {
            binding: binding.identity,
            version: 0,
        }) {
            Ok(reference) => reference,
            Err(ERROR_FRAME_CAPACITY) => return Ok(None),
            Err(error) => return Err(error),
        };
        initially_fulfilled[initially_fulfilled_count] = reference;
        initially_fulfilled_count += 1;

        let mut earlier = 0usize;
        while earlier < binding_index {
            let previous = bindings[earlier];
            if previous.identity == binding.identity
                || names_equal(
                    names,
                    NameSpan {
                        start: previous.name_offset as usize,
                        length: previous.name_length as usize,
                    },
                    names,
                    NameSpan {
                        start: binding.name_offset as usize,
                        length: binding.name_length as usize,
                    },
                ) && previous.identity.frame_depth == binding.identity.frame_depth
            {
                return Ok(None);
            }
            earlier += 1;
        }
        binding_index += 1;
    }

    let mut loop_reference = None;

    let mut node_count = 0usize;
    let mut step_count = 0u32;
    let mut cursor = routine_start;
    while cursor < routine_end {
        if node_count == nodes.len() || node_count == MAX_DEPENDENCY_PROGRAMLET_NODES {
            return Ok(None);
        }
        let (token_count, next_codelet) = collect_sentence_at(
            words,
            base_codelet + codelet_count,
            base_codelet,
            codelet_count,
            cursor,
        )?;
        if next_codelet > routine_end {
            return Ok(None);
        }
        let sentence_view = SentenceView::new(words, base_codelet + cursor, token_count);
        let mut sentence = ParsedSentence::empty();
        let parse_error = parse_programlet_dependency_sentence(&sentence_view, &mut sentence);
        if parse_error != 0 {
            if contains_marked_token(&sentence_view, CONDITIONAL) {
                return Ok(None);
            }
            return Err(parse_error);
        }
        if sentence.mood != DEONTIC {
            return Ok(None);
        }

        let mut effects = SentenceEffects::EMPTY;
        let effect_error = derive_sentence_effects(&sentence, &sentence_view, &mut effects);
        if effect_error != 0 {
            return Err(effect_error);
        }

        let mut node = DependencyNode::EMPTY;
        node.opaque = effects.opaque || !is_supported_local_action(&sentence, &sentence_view);
        let mut effect_index = 0usize;
        while effect_index < effects.reference_count {
            let effect = effects.references[effect_index];
            let Some(binding_index) =
                resolve_visible_binding(&sentence_view, effect.name, names, bindings)
            else {
                node.opaque = true;
                effect_index += 1;
                continue;
            };
            let binding = bindings[binding_index];
            // Apply the declared type to reads, channels, and output targets
            // alike. In particular, a mismatched destination must not receive
            // an SSA version and enter the worker path.
            if effect.value_kind != 0
                && binding.value_kind != 0
                && !programlet_type_matches(effect.value_kind, binding.value_kind)
            {
                node.opaque = true;
            }
            if effect.access == REFERENCE_CHANNEL {
                // **channel**, Pyac compound `dwac hl6n` (OEWN
                // `n:06271913-n`, “a means of communication or access”): the
                // effect passes through this named route, so use its stable
                // version-zero binding identity for ordering.
                let channel = match identity_table.intern(VersionedBinding {
                    binding: binding.identity,
                    version: 0,
                }) {
                    Ok(reference) => reference,
                    Err(ERROR_FRAME_CAPACITY) => return Ok(None),
                    Err(error) => return Err(error),
                };
                if !node.channels[..node.channel_count as usize].contains(&channel) {
                    if node.channel_count as usize == node.channels.len() {
                        return Ok(None);
                    }
                    node.channels[node.channel_count as usize] = channel;
                    node.channel_count += 1;
                }
            }
            if effect.access == REFERENCE_READ {
                let reference = identity_table
                    .intern(VersionedBinding {
                        binding: binding.identity,
                        version: versions[binding_index],
                    })
                    .map_err(|error| error)?;
                if node.read_count as usize == node.reads.len() {
                    return Ok(None);
                }
                node.reads[node.read_count as usize] = reference;
                node.read_count += 1;
            }
            effect_index += 1;
        }

        effect_index = 0;
        while effect_index < effects.reference_count {
            let effect = effects.references[effect_index];
            if effect.access == REFERENCE_WRITE {
                let Some(binding_index) =
                    resolve_visible_binding(&sentence_view, effect.name, names, bindings)
                else {
                    node.opaque = true;
                    effect_index += 1;
                    continue;
                };
                let binding = bindings[binding_index];
                if !binding.writable || write_binding_seen(&node, &identity_table, binding.identity)
                {
                    return Ok(None);
                }
                let Some(next_version) = versions[binding_index].checked_add(1) else {
                    return Ok(None);
                };
                let reference = identity_table
                    .intern(VersionedBinding {
                        binding: binding.identity,
                        version: next_version,
                    })
                    .map_err(|error| error)?;
                if node.write_count as usize == node.writes.len() {
                    return Ok(None);
                }
                node.writes[node.write_count as usize] = reference;
                node.write_count += 1;
                versions[binding_index] = next_version;
            }
            effect_index += 1;
        }
        if effects.loop_index_read {
            if node.read_count as usize == node.reads.len() {
                return Ok(None);
            }
            let reference = if let Some(reference) = loop_reference {
                reference
            } else {
                let reference = match identity_table.intern(VersionedBinding {
                    binding: BindingIdentity {
                        frame_depth,
                        storage_kind: BINDING_LOOP_REGISTER,
                        slot_index: FROM_INDEX,
                    },
                    version: 0,
                }) {
                    Ok(reference) => reference,
                    Err(ERROR_FRAME_CAPACITY) => return Ok(None),
                    Err(error) => return Err(error),
                };
                loop_reference = Some(reference);
                reference
            };
            node.reads[node.read_count as usize] = reference;
            node.read_count += 1;
            if !initially_fulfilled[..initially_fulfilled_count].contains(&reference) {
                if initially_fulfilled_count == initially_fulfilled.len() {
                    return Ok(None);
                }
                initially_fulfilled[initially_fulfilled_count] = reference;
                initially_fulfilled_count += 1;
            }
        }
        nodes[node_count] = node;
        node_count += 1;
        step_count =
            step_count.saturating_add(if contains_marked_token(&sentence_view, CONDITIONAL) {
                2
            } else {
                1
            });
        cursor = next_codelet;
    }

    Ok(Some(DependencyGraphShape {
        node_count,
        identity_count: identity_table.len(),
        initially_fulfilled_count,
        step_count,
    }))
}

fn resolve_visible_binding(
    source: &SentenceView<'_, impl VliwWord>,
    name: NameSpan,
    names: &[u32; MAX_PROGRAMLET_SYMBOL_WORDS],
    bindings: &[NamedDependencyBinding],
) -> Option<usize> {
    let mut match_index = None;
    let mut match_depth = 0u32;
    let mut index = 0usize;
    while index < bindings.len() {
        let binding = bindings[index];
        if names_equal(
            source,
            name,
            names,
            NameSpan {
                start: binding.name_offset as usize,
                length: binding.name_length as usize,
            },
        ) {
            if match_index.is_some() {
                if binding.identity.frame_depth == match_depth {
                    return None;
                }
                if binding.identity.frame_depth > match_depth {
                    match_index = Some(index);
                    match_depth = binding.identity.frame_depth;
                }
            } else {
                match_index = Some(index);
                match_depth = binding.identity.frame_depth;
            }
        }
        index += 1;
    }
    match_index
}

fn write_binding_seen(
    node: &DependencyNode,
    identities: &ReferenceIdentityTable<'_>,
    binding: BindingIdentity,
) -> bool {
    let mut index = 0usize;
    while index < node.write_count as usize {
        if identities
            .resolve(node.writes[index])
            .is_some_and(|reference| reference.binding == binding)
        {
            return true;
        }
        index += 1;
    }
    false
}
