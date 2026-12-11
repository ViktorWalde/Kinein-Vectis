//! Responsibility: why a request ends without its result, one named cause for each reason.
//!
//! Role: specialist
//! Commanded by: crates/base/src/lib.rs
//! Criticality: degraded
//! Documented in: docs/crates/base.md, section "The files"
//!
//! An expired deadline and a cancellation are distinct causes, and neither is reported as a stale
//! result: a deadline reported as stale tells the person to repeat a request that fails the same
//! way (docs/architecture/execution.md, section "Invariants", E7; docs/risks/failure-modes.md,
//! FM-19).

use std::error::Error;
use std::fmt;

/// The cause that ends a request before its result.
///
/// The type is not `#[non_exhaustive]`, so a caller matches each cause by name, and a cause added
/// here stops the build of every `match` that has no arm for it and no wildcard. Measured on
/// 2026-12-11 with rustc 1.100.1: a `match` that leaves a variant out fails with E0004, and one
/// with a wildcard builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interruption {
    /// The deadline of the request expired before its result.
    DeadlineExceeded,
    /// The request was cancelled before its result.
    RequestCancelled,
}

impl fmt::Display for Interruption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeadlineExceeded => f.write_str("the deadline of the request expired"),
            Self::RequestCancelled => f.write_str("the request was cancelled"),
        }
    }
}

impl Error for Interruption {}

#[cfg(test)]
mod tests {
    use super::Interruption;

    const CAUSES: [Interruption; 2] = [
        Interruption::DeadlineExceeded,
        Interruption::RequestCancelled,
    ];

    #[test]
    fn each_cause_has_a_text_of_its_own() {
        let deadline = Interruption::DeadlineExceeded.to_string();
        let cancelled = Interruption::RequestCancelled.to_string();
        assert!(
            deadline.contains("deadline"),
            "DeadlineExceeded reads: {deadline}"
        );
        assert!(
            cancelled.contains("cancelled"),
            "RequestCancelled reads: {cancelled}"
        );
        assert_ne!(deadline, cancelled);
    }

    #[test]
    fn no_cause_reads_as_a_stale_result() {
        for cause in CAUSES {
            let text = cause.to_string();
            assert!(!text.contains("stale"), "{cause:?} reads: {text}");
        }
    }

    #[test]
    fn the_causes_are_distinct_values() {
        assert_ne!(
            Interruption::DeadlineExceeded,
            Interruption::RequestCancelled
        );
    }
}
