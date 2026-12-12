//! Responsibility: when the time of a request runs out: a deadline at an instant, and its expiry.
//!
//! Role: specialist
//! Commanded by: crates/base/src/lib.rs
//! Criticality: availability, degraded
//! Documented in: docs/crates/base.md, section "The files"
//!
//! A deadline expires exactly at its instant, read through the `Clock` port, so a test proves it
//! one tick before and at the instant with the `FakeClock`, and never sleeps
//! (docs/engineering/definition-of-done.md, M1-9; docs/architecture/execution.md, section
//! "Invariants", E10). A deadline that never expires leaves a hung tool on its job (E2), hence
//! `availability`; one that expires early ends a request with `DeadlineExceeded` before its time,
//! hence `degraded`.

use crate::clock::{Clock, Instant};

/// The instant at which a request or a job runs out of time (docs/glossary.md, "deadline").
///
/// Its expiry ends the work with its own cause, `DeadlineExceeded`
/// (docs/architecture/execution.md, section "Invariants", E7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Deadline(Instant);

impl Deadline {
    /// The deadline that expires at `instant`.
    #[must_use]
    pub const fn at(instant: Instant) -> Self {
        Self(instant)
    }

    /// Whether the deadline has expired on `clock`: from its instant on, and never before it.
    #[must_use]
    pub fn is_expired(self, clock: &dyn Clock) -> bool {
        clock.now() >= self.0
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::Deadline;
    use crate::{Clock, FakeClock};

    const TICK: Duration = Duration::from_nanos(1);

    #[test]
    fn a_deadline_expires_exactly_at_its_instant() {
        let timeout = Duration::from_millis(10);
        let one_tick_before = timeout
            .checked_sub(TICK)
            .expect("the timeout is above one tick");
        let one_tick_after = timeout.checked_add(TICK).expect("in range");
        let cases = [
            ("before any time passes", Duration::ZERO, false),
            ("one tick before the instant", one_tick_before, false),
            ("at the instant", timeout, true),
            ("one tick after the instant", one_tick_after, true),
        ];
        for (name, elapsed, expired) in cases {
            let clock = FakeClock::new();
            let deadline = Deadline::at(clock.now().checked_add(timeout).expect("in range"));
            clock.advance(elapsed);
            assert_eq!(deadline.is_expired(&clock), expired, "case: {name}");
        }
    }

    #[test]
    fn a_deadline_at_the_present_instant_has_expired() {
        let clock = FakeClock::new();
        let deadline = Deadline::at(clock.now());
        assert!(deadline.is_expired(&clock));
    }

    #[test]
    fn a_deadline_stays_expired_as_time_goes_on() {
        let clock = FakeClock::new();
        let deadline = Deadline::at(clock.now().checked_add(TICK).expect("in range"));
        clock.advance(TICK);
        for _ in 0..100 {
            assert!(deadline.is_expired(&clock), "at {:?}", clock.now());
            clock.advance(Duration::from_secs(1));
        }
    }
}
