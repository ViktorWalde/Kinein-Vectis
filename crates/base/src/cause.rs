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

/// The cause that ends a request or a work item before its result (docs/glossary.md, "deadline"
/// and "cancellation").
///
/// The type is not `#[non_exhaustive]`, so a caller matches each cause by name, and a cause added
/// here stops the build of every `match` that has no arm for it and no wildcard. Measured on
/// 2026-12-11 with rustc 1.100.1: a `match` that leaves a variant out fails with E0004, and one
/// with a wildcard builds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Interruption {
    /// The deadline expired before the result.
    DeadlineExceeded,
    /// The request or the work item was cancelled before its result.
    RequestCancelled,
}

impl fmt::Display for Interruption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DeadlineExceeded => f.pad("the deadline expired before the result"),
            Self::RequestCancelled => f.pad("the work was cancelled before its result"),
        }
    }
}

impl Error for Interruption {}

#[cfg(test)]
mod tests {
    use super::Interruption;

    /// Every cause. The `match` has no wildcard, so a cause added to the type fails to build here,
    /// beside the list it has to join.
    fn every_cause() -> Vec<Interruption> {
        let causes = vec![
            Interruption::DeadlineExceeded,
            Interruption::RequestCancelled,
        ];
        for cause in &causes {
            match cause {
                Interruption::DeadlineExceeded | Interruption::RequestCancelled => {}
            }
        }
        causes
    }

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
        for cause in every_cause() {
            let text = cause.to_string();
            assert!(!text.contains("stale"), "{cause:?} reads: {text}");
        }
    }

    #[test]
    fn the_text_of_a_cause_takes_the_width_and_the_alignment() {
        for cause in every_cause() {
            let text = cause.to_string();
            assert_eq!(
                format!("{cause:>width$}", width = text.len() + 3),
                format!("   {text}")
            );
            assert_eq!(
                format!("{cause:<width$}|", width = text.len() + 2),
                format!("{text}  |")
            );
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
