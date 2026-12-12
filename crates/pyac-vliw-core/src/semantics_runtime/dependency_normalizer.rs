use super::*;

#[path = "dependency_normalizer/bindings.rs"]
mod bindings;
#[path = "dependency_normalizer/normalize.rs"]
mod normalize;
#[path = "dependency_normalizer/supported.rs"]
mod supported;

pub use bindings::collect_programlet_dependency_bindings;
pub use normalize::normalize_programlet_dependency_nodes;
pub(super) use supported::{is_supported_local_action, is_supported_vector_local_action};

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
