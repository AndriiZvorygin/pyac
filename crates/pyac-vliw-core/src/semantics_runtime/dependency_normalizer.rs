use super::programlet_effects::{
    REFERENCE_CHANNEL, REFERENCE_READ, REFERENCE_WRITE, SentenceEffects, derive_sentence_effects,
};
use super::programlet_vector_composition::is_programlet_dot_product_store;
use super::*;

/// Maximum action sentences accepted by the bounded runtime normalizer. A
/// longer region can still execute through the ordinary sequential path.
pub const MAX_DEPENDENCY_PROGRAMLET_NODES: usize = 64;
pub const MAX_DEPENDENCY_PROGRAMLET_BINDINGS: usize =
    MAX_PROGRAMLET_LOCAL_SLOTS + MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS + MAX_PROGRAMLET_ARGUMENTS;
pub const MAX_DEPENDENCY_PROGRAMLET_IDENTITIES: usize =
    MAX_DEPENDENCY_PROGRAMLET_BINDINGS + MAX_DEPENDENCY_PROGRAMLET_NODES + 1;

/// Maps one visible source name to its physical frame binding. Name offsets
/// address the invocation's existing symbol-word table.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NamedDependencyBinding {
    pub name_offset: u32,
    pub name_length: u32,
    pub identity: BindingIdentity,
    /// Runtime category of the named frame value. Zero means the caller does
    /// not know it and typed-case compatibility cannot be checked here.
    pub value_kind: u32,
    pub writable: bool,
}

impl NamedDependencyBinding {
    pub const EMPTY: Self = Self {
        name_offset: 0,
        name_length: 0,
        identity: BindingIdentity {
            frame_depth: 0,
            storage_kind: 0,
            slot_index: 0,
        },
        value_kind: 0,
        writable: false,
    };
}

/// Sizes produced while normalizing a flat action region. The caller owns all
/// output buffers and passes the returned prefixes to `build_dependency_waves`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DependencyGraphShape {
    pub node_count: usize,
    pub identity_count: usize,
    pub initially_fulfilled_count: usize,
    pub step_count: u32,
}

/// Collect the named frame bindings the normalizer can resolve. Arguments are
/// input values; scalar/vector locals retain their runtime slot identity;
/// mutable vectors backed by working storage use the shared storage identity.
pub fn collect_programlet_dependency_bindings(
    frames: &ProgramletStack,
    frame_index: usize,
    frame_depth: u32,
    bindings: &mut [NamedDependencyBinding],
) -> Result<usize, u32> {
    if frame_index >= MAX_PROGRAMLET_CALL_DEPTH || frame_depth as usize >= MAX_PROGRAMLET_CALL_DEPTH
    {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let frame = array_at!(frames.controls, frame_index);
    if frame.argument_count as usize > MAX_PROGRAMLET_ARGUMENTS {
        return Err(ERROR_MALFORMED_PROGRAM);
    }
    let mut used = 0usize;
    let arguments = array_at!(frames.arguments, frame_index);
    let mut index = 0usize;
    while index < frame.argument_count as usize {
        let argument = array_at!(arguments, index);
        if argument.name_length != 0 {
            let (identity, writable) = match argument.vector_source_kind {
                programlet_frame::VECTOR_SOURCE_LOCAL => (
                    BindingIdentity {
                        frame_depth: argument.vector_source_frame,
                        storage_kind: BINDING_VECTOR_LOCAL,
                        slot_index: argument.vector_source_index,
                    },
                    false,
                ),
                programlet_frame::VECTOR_SOURCE_WORKING_STORAGE => (
                    BindingIdentity {
                        frame_depth: 0,
                        storage_kind: BINDING_WORKING_STORAGE,
                        slot_index: argument.vector_source_index,
                    },
                    false,
                ),
                programlet_frame::VECTOR_SOURCE_STORAGE => (
                    BindingIdentity {
                        frame_depth: 0,
                        storage_kind: BINDING_EXTERNAL_STORAGE,
                        slot_index: argument.vector_source_index,
                    },
                    false,
                ),
                _ => (
                    BindingIdentity {
                        frame_depth,
                        storage_kind: BINDING_ARGUMENT,
                        slot_index: index as u32,
                    },
                    false,
                ),
            };
            push_named_binding(
                bindings,
                &mut used,
                argument.name_offset,
                argument.name_length,
                identity,
                argument.value_kind,
                writable,
            )?;
        }
        index += 1;
    }

    let slots = array_at!(frames.slots, frame_index);
    index = 0;
    while index < MAX_PROGRAMLET_LOCAL_SLOTS {
        let slot = array_at!(slots, index);
        if slot.kind != 0 {
            push_named_binding(
                bindings,
                &mut used,
                slot.name_offset,
                slot.name_length,
                BindingIdentity {
                    frame_depth,
                    storage_kind: BINDING_NUMERIC_LOCAL,
                    slot_index: index as u32,
                },
                slot.value_kind,
                matches!(slot.kind, 1 | 3),
            )?;
        }
        index += 1;
    }

    let vector_slots = array_at!(frames.vector_slots, frame_index);
    index = 0;
    while index < MAX_PROGRAMLET_VECTOR_LOCAL_SLOTS {
        let slot = array_at!(vector_slots, index);
        if slot.value_kind != 0 {
            let identity = if slot.storage_binding == 0 {
                BindingIdentity {
                    frame_depth,
                    storage_kind: BINDING_VECTOR_LOCAL,
                    slot_index: index as u32,
                }
            } else {
                BindingIdentity {
                    frame_depth: 0,
                    storage_kind: BINDING_WORKING_STORAGE,
                    slot_index: slot.storage_binding - 1,
                }
            };
            push_named_binding(
                bindings,
                &mut used,
                slot.name_offset,
                slot.name_length,
                identity,
                slot.value_kind,
                true,
            )?;
        }
        index += 1;
    }
    Ok(used)
}

fn push_named_binding(
    bindings: &mut [NamedDependencyBinding],
    used: &mut usize,
    name_offset: u32,
    name_length: u32,
    identity: BindingIdentity,
    value_kind: u32,
    writable: bool,
) -> Result<(), u32> {
    if name_length == 0 || *used == bindings.len() {
        return Err(ERROR_FRAME_CAPACITY);
    }
    bindings[*used] = NamedDependencyBinding {
        name_offset,
        name_length,
        identity,
        value_kind,
        writable,
    };
    *used += 1;
    Ok(())
}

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

pub(super) fn is_supported_local_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    if contains_marked_token(tokens, CONDITIONAL) {
        if sentence.field(DESTINATION).is_some_and(|destination| {
            let mut name = NameSpan::EMPTY;
            let mut kind = 0;
            typed_name_span(tokens, destination, &mut name, &mut kind) == 0
                && kind == VALUE_VECTOR_FLOAT
        }) {
            return false;
        }
        let mut arms = ProgramletConditionalActionArms {
            conditional_at: 0,
            first_start: 0,
            first_end: 0,
            first_action: ParsedSentence::empty(),
            alternative_start: 0,
            alternative_end: 0,
            alternative: ParsedSentence::empty(),
            has_alternative: false,
        };
        if parse_programlet_conditional_action_arms(tokens, &mut arms) != 0 || !arms.has_alternative
        {
            return false;
        }
        let (Some(first_tokens), Some(alternative_tokens), Some(first), Some(alternative)) = (
            tokens.subview(arms.first_start, arms.first_end - arms.first_start),
            tokens.subview(
                arms.alternative_start,
                arms.alternative_end - arms.alternative_start,
            ),
            rebase_programlet_sentence(arms.first_action, arms.first_start),
            rebase_programlet_sentence(arms.alternative, arms.alternative_start),
        ) else {
            return false;
        };
        if !is_supported_local_action(&first, &first_tokens)
            || !is_supported_local_action(&alternative, &alternative_tokens)
        {
            return false;
        }
        let mut effects = SentenceEffects::EMPTY;
        return derive_sentence_effects(sentence, tokens, &mut effects) == 0 && !effects.opaque;
    }
    if contains_marked_token(tokens, DEPENDENT_CLAUSE) {
        return false;
    }
    if super::programlet_actions::is_supported_text_action(sentence, tokens) {
        return true;
    }
    let verb = sentence_at!(*tokens, sentence.verb_start);
    if is_supported_rank_two_dot_product_store(sentence, tokens) {
        return true;
    }
    if let Some(destination) = sentence.field(DESTINATION) {
        let mut output_name = NameSpan::EMPTY;
        let mut output_kind = 0;
        if typed_name_span(tokens, destination, &mut output_name, &mut output_kind) == 0
            && output_kind == VALUE_VECTOR_FLOAT
        {
            return is_supported_vector_local_action(sentence, tokens, verb);
        }
    }
    if sentence.verb_length != 1 {
        return false;
    }
    let supported = matches!(
        verb,
        PLUS | SUBTRACT | MULTIPLY | DIVIDE | EXPONENTIAL | XOR | REMAINS | INVERT | BOOLEAN_VERB
    );
    if !supported {
        return false;
    }
    let Some(destination) = sentence.field(DESTINATION) else {
        return false;
    };
    let mut output_name = NameSpan::EMPTY;
    let mut output_kind = 0;
    if typed_name_span(tokens, destination, &mut output_name, &mut output_kind) != 0
        || (verb == BOOLEAN_VERB && output_kind != VALUE_BOOLEAN)
        || (verb != BOOLEAN_VERB && output_kind != VALUE_NUMBER)
    {
        return false;
    }
    let mut index = 0usize;
    while index < sentence.field_count {
        if !matches!(
            array_at!(sentence.fields, index).role,
            ACCUSATIVE
                | SOURCE
                | INSTRUMENTAL
                | COMITATIVE
                | PERLATIVE
                | SEQUENCE_WAY
                | DESTINATION
        ) {
            return false;
        }
        index += 1;
    }
    true
}

fn is_supported_rank_two_dot_product_store(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
) -> bool {
    const REQUIRED_ROLES: [u32; 5] = [
        ACCUSATIVE,
        INSTRUMENTAL,
        DESTINATION,
        LOCATIVE,
        SEQUENCE_WAY,
    ];

    if !is_programlet_dot_product_store(sentence, tokens)
        || sentence.field_count != REQUIRED_ROLES.len()
    {
        return false;
    }
    let mut field_index = 0;
    while field_index < sentence.field_count {
        let role = array_at!(sentence.fields, field_index).role;
        if !REQUIRED_ROLES.contains(&role) {
            return false;
        }
        field_index += 1;
    }
    for role in REQUIRED_ROLES {
        if sentence.field(role).is_none() {
            return false;
        }
    }

    // This signature distinguishes a row from each matrix and a lane in the
    // output. Its operands are typed by the enclosing routine signature, so
    // their action fields are intentionally bare names.
    let mut effects = SentenceEffects::EMPTY;
    derive_sentence_effects(sentence, tokens, &mut effects) == 0
        && !effects.opaque
        && effects.loop_index_read
}

pub(super) fn is_supported_vector_local_action(
    sentence: &ParsedSentence,
    tokens: &SentenceView<'_, impl VliwWord>,
    verb: u32,
) -> bool {
    use super::programlet_vector_actions::{
        DIVIDE_VERB, EXPONENTIAL_VERB, MAXIMUM_FIRST, MAXIMUM_SECOND, MINIMUM_FIRST,
        MINIMUM_SECOND, SUBTRACT_VERB,
    };

    let expected_roles: &[u32] = match verb {
        PLUS if sentence.verb_length == 1 => &[SOURCE, COMITATIVE, DESTINATION],
        MAXIMUM_FIRST
            if sentence.verb_length == 2
                && sentence_at!(*tokens, sentence.verb_start + 1) == MAXIMUM_SECOND =>
        {
            &[SOURCE, COMITATIVE, DESTINATION]
        }
        MINIMUM_FIRST
            if sentence.verb_length == 2
                && sentence_at!(*tokens, sentence.verb_start + 1) == MINIMUM_SECOND =>
        {
            &[SOURCE, COMITATIVE, DESTINATION]
        }
        MULTIPLY | SUBTRACT_VERB | DIVIDE_VERB if sentence.verb_length == 1 => {
            &[SOURCE, COMITATIVE, DESTINATION]
        }
        EXPONENTIAL_VERB if sentence.verb_length == 1 => &[SOURCE, DESTINATION],
        _ => return false,
    };
    if sentence.field_count != expected_roles.len() {
        return false;
    }
    let mut seen = 0u32;
    let mut index = 0usize;
    while index < sentence.field_count {
        let role = array_at!(sentence.fields, index).role;
        let Some(role_index) = expected_roles.iter().position(|expected| *expected == role) else {
            return false;
        };
        let bit = 1u32 << role_index;
        if seen & bit != 0 {
            return false;
        }
        seen |= bit;
        index += 1;
    }
    seen == (1u32 << expected_roles.len()) - 1
}
