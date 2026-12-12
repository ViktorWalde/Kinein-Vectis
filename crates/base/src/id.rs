//! Responsibility: the identity of a request, of a job and of a generation, each a type of its own.
//!
//! Role: specialist
//! Commanded by: crates/base/src/lib.rs
//! Criticality: data, availability
//! Documented in: docs/crates/base.md, section "The files"
//!
//! The three ids are distinct types, so one never passes as another, nor as a bare integer. A
//! `Generation` only grows: a result of an older generation is never applied over a newer one
//! (docs/architecture/execution.md, section "Invariants", E6; docs/risks/failure-modes.md, FM-10).
//! A defect here applies a stale result to the text of a document, hence the level `data`. The
//! successor of the last generation panics, and a panic ends the core
//! (docs/architecture/execution.md, section "Invariants", E5), hence `availability`.

/// The id of a request: every request has one (docs/architecture/contract.md, section "The
/// contract").
///
/// Its form on the wire is decided with the contract (P04); this type is the id inside the core.
///
/// A `RequestId` passes where one is expected:
///
/// ```
/// use kinein_base::RequestId;
/// fn answer(_: RequestId) {}
/// answer(RequestId::new(7));
/// ```
///
/// A `JobId` does not:
///
/// ```compile_fail,E0308
/// use kinein_base::{JobId, RequestId};
/// fn answer(_: RequestId) {}
/// answer(JobId::new(7));
/// ```
///
/// Nor a `Generation`:
///
/// ```compile_fail,E0308
/// use kinein_base::{Generation, RequestId};
/// fn answer(_: RequestId) {}
/// answer(Generation::FIRST);
/// ```
///
/// Nor a bare integer:
///
/// ```compile_fail,E0308
/// use kinein_base::RequestId;
/// fn answer(_: RequestId) {}
/// answer(7_u64);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(u64);

impl RequestId {
    /// The request numbered `number`.
    #[must_use]
    pub const fn new(number: u64) -> Self {
        Self(number)
    }
}

/// The id of a job, a long operation that runs outside the loop (docs/architecture/execution.md,
/// section "The life of a job").
///
/// A `JobId` passes where one is expected:
///
/// ```
/// use kinein_base::JobId;
/// fn report(_: JobId) {}
/// report(JobId::new(7));
/// ```
///
/// A `RequestId` does not:
///
/// ```compile_fail,E0308
/// use kinein_base::{JobId, RequestId};
/// fn report(_: JobId) {}
/// report(RequestId::new(7));
/// ```
///
/// Nor a `Generation`:
///
/// ```compile_fail,E0308
/// use kinein_base::{Generation, JobId};
/// fn report(_: JobId) {}
/// report(Generation::FIRST);
/// ```
///
/// Nor a bare integer:
///
/// ```compile_fail,E0308
/// use kinein_base::JobId;
/// fn report(_: JobId) {}
/// report(7_u64);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct JobId(u64);

impl JobId {
    /// The job numbered `number`.
    #[must_use]
    pub const fn new(number: u64) -> Self {
        Self(number)
    }
}

/// The counter of a context that tells whether a result is stale (docs/glossary.md, "generation").
///
/// It starts at [`Generation::FIRST`] and moves only to its successor, which compares greater than
/// it. A `Generation` is a copied value, so the successor of the same value taken twice is the same
/// generation: the one owner of a context moves its generation, and a result compares its own
/// against that one (docs/architecture/execution.md, section "Invariants", E6).
///
/// No constructor takes an integer, neither the field:
///
/// ```compile_fail,E0423
/// use kinein_base::Generation;
/// let _ = Generation(7);
/// ```
///
/// nor a conversion:
///
/// ```compile_fail,E0277
/// use kinein_base::Generation;
/// let _: Generation = 7_u64.into();
/// ```
///
/// A `Generation` passes where one is expected:
///
/// ```
/// use kinein_base::Generation;
/// fn apply_if_current(_: Generation) {}
/// apply_if_current(Generation::FIRST.next());
/// ```
///
/// A `RequestId` does not:
///
/// ```compile_fail,E0308
/// use kinein_base::{Generation, RequestId};
/// fn apply_if_current(_: Generation) {}
/// apply_if_current(RequestId::new(7));
/// ```
///
/// Nor a `JobId`:
///
/// ```compile_fail,E0308
/// use kinein_base::{Generation, JobId};
/// fn apply_if_current(_: Generation) {}
/// apply_if_current(JobId::new(7));
/// ```
///
/// Nor a bare integer:
///
/// ```compile_fail,E0308
/// use kinein_base::Generation;
/// fn apply_if_current(_: Generation) {}
/// apply_if_current(7_u64);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Generation(u64);

impl Generation {
    /// The generation a context starts with.
    pub const FIRST: Self = Self(0);

    /// The generation after this one, greater than it.
    ///
    /// # Panics
    ///
    /// When the counter of 64 bits is exhausted, a broken invariant (E5): at one generation per
    /// nanosecond, the 2^64 values last 2^64 / (10^9 * 86,400 * 365.25), about 584 years.
    #[must_use]
    pub fn next(self) -> Self {
        Self(
            self.0
                .checked_add(1)
                .expect("a generation of 64 bits is not exhausted within the life of a process"),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Generation, JobId, RequestId};

    #[test]
    fn the_successor_of_a_generation_is_greater() {
        let first = Generation::FIRST;
        let second = first.next();
        let third = second.next();
        assert!(second > first);
        assert!(third > second);
        assert!(third > first);
    }

    #[test]
    fn each_successor_is_a_generation_not_seen_before() {
        let mut seen = vec![Generation::FIRST];
        let mut current = Generation::FIRST;
        for _ in 0..100 {
            current = current.next();
            assert!(
                !seen.contains(&current),
                "{current:?} repeats an earlier generation"
            );
            seen.push(current);
        }
    }

    #[test]
    #[should_panic(expected = "a generation of 64 bits is not exhausted")]
    fn the_last_generation_has_no_successor() {
        let last = Generation(u64::MAX);
        assert!(last.next() > last);
    }

    #[test]
    fn ids_of_the_same_number_are_equal_and_of_different_numbers_are_not() {
        assert_eq!(RequestId::new(3), RequestId::new(3));
        assert_ne!(RequestId::new(3), RequestId::new(4));
        assert_eq!(JobId::new(3), JobId::new(3));
        assert_ne!(JobId::new(3), JobId::new(4));
    }
}
