//! The time source, made explicit.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! The Electron version calls `Date.now()` inline in five places
//! (`web/lib/state-machine.js` and `web/lib/tray-manager.js`). That is
//! untestable at 20-minute scale, so time enters the domain as a parameter
//! and this module supplies the two implementations of it.

/// A source of the current time.
///
/// READS: the system clock (or, for `FixedClock`, a stored value).
/// WRITES: nothing -- a clock is queried, never mutated, except by
/// `FixedClock::advance`, which exists so tests can move time deliberately.
pub trait Clock {
    /// The current time, in milliseconds since the Unix epoch.
    ///
    /// The same quantity as JavaScript's `Date.now()`.
    fn now_millis(&self) -> i64;
}

/// The production clock: the system clock.
///
/// READS: the operating system's wall clock.
/// WRITES: nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl SystemClock {
    /// The system clock.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    ///
    /// There is exactly one system clock and it carries no state, so this is
    /// a unit value rather than something that needs building.
    pub const fn new() -> Self {
        SystemClock
    }
}

impl Clock for SystemClock {
    fn now_millis(&self) -> i64 {
        use std::time::{SystemTime, UNIX_EPOCH};

        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis() as i64)
            .unwrap_or(0)
    }
}

/// A clock that only moves when told to.
///
/// READS: a stored millisecond value.
/// WRITES: that value, through `advance` and `set`.
///
/// The cycle's deadline arithmetic spans 20 minutes. A test that actually
/// waited would take 20 minutes; a test that used the system clock would be
/// flaky at every boundary. This clock moves in exact steps so the
/// assertions can be exact rather than approximate.
#[derive(Debug, Clone, Copy)]
pub struct FixedClock {
    current_millis: i64,
}

impl FixedClock {
    /// A clock reading the given time.
    ///
    /// READS: nothing.
    /// WRITES: the clock's stored value.
    ///
    /// This is the clock's one birth: a clock is born at a known instant.
    /// (GDLTDD's no-`new` rule applies to functions whose only purpose is to
    /// receive a parameter that ought to be a field of an owning type; a
    /// clock genuinely has no owner and no other way to start.)
    pub fn starting_at(millis: i64) -> Self {
        FixedClock {
            current_millis: millis,
        }
    }

    /// Move the clock forward by a duration.
    ///
    /// READS: the clock's stored value.
    /// WRITES: the clock's stored value.
    pub fn advance(&mut self, millis: i64) {
        self.current_millis += millis;
    }

    /// Move the clock to an absolute time.
    ///
    /// READS: nothing.
    /// WRITES: the clock's stored value.
    ///
    /// For a test that needs to be exactly on a deadline rather than near it.
    pub fn set(&mut self, millis: i64) {
        self.current_millis = millis;
    }
}

impl Clock for FixedClock {
    fn now_millis(&self) -> i64 {
        self.current_millis
    }
}
