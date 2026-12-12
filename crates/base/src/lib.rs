//! Responsibility: the public API of base, the vocabulary with no I/O that every crate shares.
//!
//! Role: orchestrator
//! Commanded by: none
//! Criticality: degraded
//! Documented in: docs/crates/base.md
//!
//! The items other crates reach are the ones this file re-exports; every module stays private
//! (docs/architecture/building-blocks.md, section "The directories"). The defects that build and
//! pass the tests change only names: two names swapped in a re-export, or an item re-exported under
//! a second name, hence the level `degraded` (docs/crates/base.md, section "The files").
//!
//! An item passes by its re-export:
//!
//! ```
//! use kinein_base::{
//!     ByteColumn, Clock, ColumnError, Deadline, Generation, Interruption, JobId, RequestId,
//! };
//! ```
//!
//! and never through its module, each of which stays private:
//!
//! ```compile_fail,E0603
//! use kinein_base::cause::Interruption;
//! ```
//!
//! ```compile_fail,E0603
//! use kinein_base::clock::Clock;
//! ```
//!
//! ```compile_fail,E0603
//! use kinein_base::column::ColumnError;
//! ```
//!
//! ```compile_fail,E0603
//! use kinein_base::deadline::Deadline;
//! ```
//!
//! ```compile_fail,E0603
//! use kinein_base::id::Generation;
//! ```
//!
//! ```compile_fail,E0603
//! use kinein_base::unit::ByteColumn;
//! ```

mod cause;
mod clock;
mod column;
mod deadline;
mod id;
mod unit;

pub use cause::Interruption;
#[cfg(any(test, feature = "test-support"))]
pub use clock::FakeClock;
pub use clock::{Clock, Instant, SteadyClock};
pub use column::{ColumnError, byte_to_scalar, byte_to_utf16, scalar_to_byte, utf16_to_byte};
pub use deadline::Deadline;
pub use id::{Generation, JobId, RequestId};
pub use unit::{ByteColumn, ByteOffset, LineIndex, ScalarColumn, Utf16Column};
