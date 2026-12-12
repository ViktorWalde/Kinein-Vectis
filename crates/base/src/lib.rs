//! Responsibility: the public API of base, the vocabulary with no I/O that every crate shares.
//!
//! Role: orchestrator
//! Commanded by: none
//! Criticality: degraded
//! Documented in: docs/crates/base.md
//!
//! The items other crates reach are the ones this file re-exports; every module stays private
//! (docs/architecture/building-blocks.md, section "The directories"). Its one defect that builds
//! and passes the tests swaps two names in a re-export, hence the level `degraded`
//! (docs/crates/base.md, section "The files").

mod cause;
mod clock;
mod deadline;
mod id;

pub use cause::Interruption;
#[cfg(any(test, feature = "test-support"))]
pub use clock::FakeClock;
pub use clock::{Clock, Instant, SteadyClock};
pub use deadline::Deadline;
pub use id::{Generation, JobId, RequestId};
