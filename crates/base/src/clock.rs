//! Responsibility: the monotonic time of the core: where it is read and how an instant is held.
//!
//! Role: specialist
//! Commanded by: crates/base/src/lib.rs
//! Criticality: availability, degraded
//! Documented in: docs/crates/base.md, section "The files"
//!
//! Every reading of time in the core goes through the `Clock` port, so a test moves time itself and
//! never sleeps (docs/architecture/execution.md, section "Invariants", E10). An `Instant` counts
//! nanoseconds from the origin of its clock, and only this file builds one: every `SteadyClock` of
//! a process counts from one origin, and a test sees the same instants in every run
//! (docs/architecture/building-blocks.md, section "Ports and adapters"). A clock that stops never
//! expires a deadline, so a hung tool keeps its job (E2), and a panic here ends the core (E5),
//! hence `availability`; a clock that runs fast ends a request early with `DeadlineExceeded`,
//! hence `degraded`.

#[cfg(any(test, feature = "test-support"))]
use std::sync::Mutex;
use std::sync::OnceLock;
use std::time::Duration;

/// A point in the monotonic time of the core process.
///
/// It counts nanoseconds from the origin of its clock, one origin per process for a
/// [`SteadyClock`]. Only a [`Clock`] gives one, and [`Instant::checked_add`] moves it forward. The
/// 2^64 nanoseconds of the count last 2^64 / (10^9 * 86,400 * 365.25), about 584 years.
///
/// An instant comes from a clock:
///
/// ```
/// use kinein_base::{Clock, Instant, SteadyClock};
/// let _: Instant = SteadyClock.now();
/// ```
///
/// Never from an integer:
///
/// ```compile_fail,E0423
/// use kinein_base::Instant;
/// let _: Instant = Instant(7);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Instant(u64);

impl Instant {
    /// The instant `by` after this one, or `None` when it falls past the range of the count.
    #[must_use]
    pub fn checked_add(self, by: Duration) -> Option<Self> {
        let by = u64::try_from(by.as_nanos()).ok()?;
        self.0.checked_add(by).map(Self)
    }
}

/// The port of time: the one way the core reads it (docs/architecture/building-blocks.md, section
/// "Ports and adapters").
///
/// `Send` and `Sync` let the work that runs outside the loop read the clock to check its deadline
/// (docs/architecture/execution.md, section "Invariants", E1). Measured on 2026-12-11 with rustc
/// 1.100.1: without them, an `Arc<dyn Clock>` moved into a scoped thread fails with E0277.
pub trait Clock: Send + Sync {
    /// The current instant, never earlier than an instant this clock gave before.
    fn now(&self) -> Instant;
}

/// The clock of the product, over the monotonic clock of the system, `std::time::Instant`.
///
/// Every `SteadyClock` counts from one origin per process, the instant of the first reading of any
/// of them, so instants read from two of them compare as the moments they were read. Measured on
/// 2026-12-11 with rustc 1.100.1 in a scratch crate: with an origin per clock, a deadline of 2 ms
/// taken from one clock had not expired on a second one 3 ms later, in 3 runs of 3.
///
/// Its order follows `std::time::Instant`, which is "no less than any previously measured instant
/// when created", "barring platform bugs" (`library/std/src/time.rs` of Rust 1.100.1).
#[derive(Clone, Copy, Debug, Default)]
pub struct SteadyClock;

/// The origin of every `SteadyClock` of the process.
static ORIGIN: OnceLock<std::time::Instant> = OnceLock::new();

impl Clock for SteadyClock {
    fn now(&self) -> Instant {
        let elapsed = ORIGIN.get_or_init(std::time::Instant::now).elapsed();
        Instant(
            u64::try_from(elapsed.as_nanos())
                .expect("a process runs for less than 2^64 nanoseconds, about 584 years"),
        )
    }
}

/// The test double of the [`Clock`] port: its time moves only when the test advances it.
///
/// It starts at the origin, so a test sees the same instants in every run. It exists in the tests
/// of base and wherever a `[dev-dependencies]` entry turns on the feature `test-support`; the CI
/// builds the product code with no test target, where the double does not exist
/// (docs/architecture/building-blocks.md, section "Ports and adapters").
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug)]
pub struct FakeClock {
    /// Behind a lock, so the test advances the clock that the code under test holds.
    now: Mutex<Instant>,
}

#[cfg(any(test, feature = "test-support"))]
impl FakeClock {
    /// A clock at the origin.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            now: Mutex::new(Instant(0)),
        }
    }

    /// Moves the clock forward by `by`.
    ///
    /// # Panics
    ///
    /// When the clock would pass the range of an [`Instant`], or when a thread panicked while it
    /// held the clock: both break the setup of the test.
    pub fn advance(&self, by: Duration) {
        let mut now = self
            .now
            .lock()
            .expect("no thread panics while it holds the fake clock");
        *now = now
            .checked_add(by)
            .expect("a test advances the fake clock within the range of an instant");
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Default for FakeClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Clock for FakeClock {
    fn now(&self) -> Instant {
        *self
            .now
            .lock()
            .expect("no thread panics while it holds the fake clock")
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use super::{Clock, FakeClock, Instant, SteadyClock};

    const TICK: Duration = Duration::from_nanos(1);

    #[test]
    fn the_fake_clock_starts_at_the_same_instant_in_every_clock() {
        assert_eq!(FakeClock::new().now(), FakeClock::new().now());
        assert_eq!(FakeClock::new().now(), FakeClock::default().now());
    }

    #[test]
    fn the_fake_clock_moves_only_when_advanced() {
        let clock = FakeClock::new();
        let start = clock.now();
        assert_eq!(clock.now(), start);
        clock.advance(TICK);
        assert_eq!(clock.now(), start.checked_add(TICK).expect("in range"));
    }

    #[test]
    fn the_fake_clock_moves_by_exactly_the_duration_given() {
        let clock = FakeClock::new();
        let start = clock.now();
        let step = Duration::from_millis(250);
        clock.advance(step);
        clock.advance(step);
        assert_eq!(clock.now(), start.checked_add(step * 2).expect("in range"));
    }

    #[test]
    fn the_code_under_test_sees_the_time_the_test_moves() {
        // Shared ownership is the case under test: the test and the code under test hold one
        // clock, as the composition root hands a clock to the crates.
        let clock = Arc::new(FakeClock::new());
        let held: Arc<dyn Clock> = clock.clone();
        let start = held.now();
        clock.advance(TICK);
        assert_eq!(held.now(), start.checked_add(TICK).expect("in range"));
    }

    #[test]
    #[should_panic(expected = "within the range of an instant")]
    fn the_fake_clock_does_not_advance_past_the_range() {
        let clock = FakeClock::new();
        clock.advance(Duration::from_nanos(u64::MAX));
        clock.advance(TICK);
    }

    #[test]
    fn an_instant_adds_a_duration_up_to_the_end_of_its_range() {
        let cases = [
            (
                "zero at the origin",
                Instant(0),
                Duration::ZERO,
                Some(Instant(0)),
            ),
            ("one tick", Instant(0), TICK, Some(Instant(1))),
            (
                "to the last instant",
                Instant(u64::MAX - 1),
                TICK,
                Some(Instant(u64::MAX)),
            ),
            (
                "zero at the last instant",
                Instant(u64::MAX),
                Duration::ZERO,
                Some(Instant(u64::MAX)),
            ),
            ("past the last instant", Instant(u64::MAX), TICK, None),
            (
                "a duration wider than the count",
                Instant(0),
                Duration::MAX,
                None,
            ),
        ];
        for (name, instant, by, expected) in cases {
            assert_eq!(instant.checked_add(by), expected, "case: {name}");
        }
    }

    #[test]
    fn the_steady_clock_moves() {
        // A stopped clock never expires a deadline. The wait is bounded by a count of readings,
        // never by a time (E10). Measured on 2026-12-11 with rustc 1.100.1 on Linux: in 1,000,000
        // trials, in debug and in release, the next reading was always later.
        let first = SteadyClock.now();
        let moved = (0..1_000_000).any(|_| SteadyClock.now() > first);
        assert!(
            moved,
            "the steady clock stayed at {first:?} for 1,000,000 readings"
        );
    }

    #[test]
    fn a_later_reading_of_the_steady_clock_is_never_earlier() {
        let first = SteadyClock.now();
        let second = SteadyClock.now();
        assert!(second >= first, "{second:?} is earlier than {first:?}");
    }

    #[test]
    fn the_port_and_its_clocks_are_send_and_sync() {
        fn send_and_sync<T: Send + Sync + ?Sized>() {}
        send_and_sync::<dyn Clock>();
        send_and_sync::<FakeClock>();
        send_and_sync::<SteadyClock>();
    }
}
