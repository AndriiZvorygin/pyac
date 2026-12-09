//! Parity probes for the CPU reference executor.
//!
//! Each probe builds a pack by hand, implements it, and returns the values as
//! JSON. They exist so `container/pyac-vliw-runtime/command/parity.sh` can diff
//! CPU against device output for the same input; a probe that cannot express a
//! case is a case the device path is not being checked on.
//!
//! Split by what each probe exercises: the collection is large enough to exceed
//! the 16 KB file limit on its own.

#[path = "probes/codelets.rs"]
mod codelets;
#[path = "probes/dispatch.rs"]
mod dispatch;
#[path = "probes/float64.rs"]
mod float64;

pub(crate) use dispatch::comparisonBasis;
