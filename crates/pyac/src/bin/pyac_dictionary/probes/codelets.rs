//! Codelet builders and the return-layout check shared by the probes.
//!
//! Split by the concern each probe exercises: the vector arithmetic probe, the
//! vector lane probes, the extreme-point probes, and the scheduler probes with
//! the return-layout failure pair. Each probe is self-contained — its
//! constants and helpers are nested inside the probe function — so the entry
//! only declares the concern modules and re-exports them, keeping the
//! `probes::codelets::…` paths unchanged for callers.

#[path = "codelets/extreme_point.rs"]
mod extreme_point;
#[path = "codelets/scheduler.rs"]
mod scheduler;
#[path = "codelets/vector_arithmetic.rs"]
mod vector_arithmetic;
#[path = "codelets/vector_lane.rs"]
mod vector_lane;

pub(crate) use extreme_point::*;
pub(crate) use scheduler::*;
pub(crate) use vector_arithmetic::*;
pub(crate) use vector_lane::*;
