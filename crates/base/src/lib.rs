//! Responsibility: the public API of base, the vocabulary with no I/O that every crate shares.
//!
//! Role: orchestrator
//! Commanded by: none
//! Criticality: data, degraded
//! Documented in: docs/crates/base.md
//!
//! The items other crates reach are the ones this file re-exports; every module stays private
//! (docs/architecture/building-blocks.md, section "The directories"). The criticality is the union
//! of the files it re-exports.

mod cause;
mod id;

pub use cause::Interruption;
pub use id::{Generation, JobId, RequestId};
