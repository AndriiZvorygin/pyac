use super::*;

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
