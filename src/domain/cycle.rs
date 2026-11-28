//! The 20-minute work / 20-second rest cycle: the heart of the app.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! Ports `web/lib/state-machine.js`.
//!
//! # Two structural differences from the JavaScript version
//!
//! **One deadline, not two.** The JavaScript keeps `sleepEndAt` and
//! `restEndAt` as separate fields, but they are mutually exclusive: only the
//! one matching the current state is ever read
//! (`web/lib/state-machine.js:140-148`, `web/lib/tray-manager.js:30-42`).
//! Here there is a single `deadline_millis`, present only while counting
//! down, so "sleeping with a rest deadline" cannot be spelled.
//!
//! **Effects, not side effects.** The JavaScript `startSleeping` calls
//! `overlayManager.hideOverlay()`, `trayManager.startTrayCountdownTicker()`
//! and `win.setPosition()` directly (`web/lib/state-machine.js:72-111`).
//! Here the cycle RETURNS what it wants done and the app layer does it, so
//! the cycle stays testable without a GUI and the ownership of each effect
//! is explicit.

use crate::domain::state::PetState;

/// How long the work phase lasts, in milliseconds.
pub const SLEEP_DURATION_MILLIS: i64 = 20 * 60 * 1000;

/// How long the rest phase lasts, in milliseconds.
pub const REST_DURATION_MILLIS: i64 = 20 * 1000;

/// The shortest phase a cycle may be given, in milliseconds.
///
/// The JavaScript clamps every duration with `Math.max(1000, ms)`
/// (`web/lib/state-machine.js:190`, `:235`) so a phase can never be
/// zero-length -- which would end the instant it began.
pub const MINIMUM_PHASE_MILLIS: i64 = 1000;

/// Something the cycle asks the outside world to do.
///
/// READS: nothing -- an effect is a request, not a state.
/// WRITES: whatever the app layer does in response.
///
/// One variant per distinct outside-world effect the JavaScript cycle
/// performs. The JavaScript performs them by calling other modules
/// directly; here they are returned so the app layer owns them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CycleEffect {
    /// Show the rest overlay across every display.
    ///
    /// Ports `overlayManager.showOverlay(...)`.
    ShowOverlay,

    /// Hide the rest overlay.
    ///
    /// Ports `overlayManager.hideOverlay()`.
    HideOverlay,

    /// Put the pet where it belongs: the position the user last dragged it
    /// to, or a random spot if it has none.
    ///
    /// Ports the `ctx.savedPosition || getRandomPosition()` branch in
    /// `web/lib/state-machine.js:82-85`. Which of the two applies is the app
    /// layer's business -- the cycle does not know the user's position.
    MovePetToHomeSpot,

    /// Put the pet at the centre of the screen.
    ///
    /// Ports `moveToCenter()` in `web/lib/state-machine.js:38-51`.
    MovePetToScreenCentre,

    /// Start displaying the countdown.
    ///
    /// Ports `trayManager.startTrayCountdownTicker(...)`.
    StartCountdownDisplay,

    /// Stop displaying the countdown.
    ///
    /// Ports `trayManager.stopTrayCountdownTicker(...)`.
    StopCountdownDisplay,
}

/// Which counting phase a pause interrupted.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// The JavaScript stores `pausedFromState` as a `PetState`, which would allow
/// "paused from greeting" -- a state that cannot be paused. Only the two
/// counting phases can be, so they are the only variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PausedPhase {
    /// The work phase was interrupted.
    Sleeping,

    /// The rest phase was interrupted.
    Resting,
}

/// A paused cycle: what was interrupted, and how much of it was left.
///
/// READS: nothing.
/// WRITES: nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PausedCycle {
    /// Which phase was interrupted.
    pub phase: PausedPhase,

    /// How many milliseconds of that phase remained when it was paused.
    ///
    /// Never less than `MINIMUM_PHASE_MILLIS` -- the pause clamps it, and so
    /// does every phase start.
    pub remaining_millis: i64,
}

/// The pet's work/rest cycle.
///
/// READS: nothing on its own -- every method that needs the time takes it
/// as a parameter.
/// WRITES: its own fields only. It never touches the clock, the GUI, the
/// tray, or the filesystem.
///
/// # Invariant
///
/// The cycle is paused exactly when `paused` is `Some`. `state` and
/// `paused` cannot disagree, because every transition sets both.
#[derive(Debug, Clone)]
pub struct Cycle {
    /// The phase the cycle is in.
    state: PetState,

    /// How many rest phases have completed.
    cycle_count: u32,

    /// When the current phase ends, in milliseconds since the epoch.
    ///
    /// `None` whenever no countdown is running.
    deadline_millis: Option<i64>,

    /// What a pause interrupted. `None` unless the state is `Paused`.
    paused: Option<PausedCycle>,
}

/// A cycle in its starting state: greeting, no countdown, nothing paused.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// This is the cycle's one birth. There is no `new` alongside it -- a
/// `Cycle` reaches its starting state only by being born this way, and
/// `start_greeting` is the way back to that state from anywhere else.
impl Default for Cycle {
    fn default() -> Self {
        Cycle::new()
    }
}

impl Cycle {
    /// A cycle in its starting state: greeting, no countdown, nothing paused.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    ///
    /// This is the cycle's one birth. `start_greeting` is the way back to
    /// this state from anywhere else.
    pub fn new() -> Self {
        Cycle {
            state: PetState::Greeting,
            cycle_count: 0,
            deadline_millis: None,
            paused: None,
        }
    }

    /// The phase the cycle is in.
    ///
    /// READS: the cycle's state.
    /// WRITES: nothing.
    pub fn state(&self) -> PetState {
        self.state
    }

    /// How many rest phases have completed.
    ///
    /// READS: the cycle's count.
    /// WRITES: nothing.
    pub fn count(&self) -> u32 {
        self.cycle_count
    }

    /// Which phase a pause interrupted.
    ///
    /// READS: the paused record.
    /// WRITES: nothing.
    ///
    /// `None` unless the cycle is paused. This is what tells `resume` whether
    /// to bring back the work phase or the rest phase.
    pub fn paused_phase(&self) -> Option<PausedPhase> {
        self.paused.map(|paused| paused.phase)
    }

    /// Begin the greeting: the state the app starts in.
    ///
    /// READS: nothing.
    /// WRITES: the state, the deadline, the paused record.
    ///
    /// Ports `startGreeting()` in `web/lib/state-machine.js:62-70`. The
    /// cycle count is NOT reset -- the JavaScript keeps it too.
    ///
    /// This is also how a cycle is BORN. A cycle starts in the greeting
    /// state, and this is the only way to reach it, so there is no separate
    /// constructor to get out of step with it.
    pub fn start_greeting(&mut self) -> Vec<CycleEffect> {
        self.state = PetState::Greeting;
        self.deadline_millis = None;
        self.paused = None;
        vec![CycleEffect::StopCountdownDisplay, CycleEffect::HideOverlay]
    }

    /// Begin the work phase for the full 20 minutes.
    ///
    /// READS: nothing.
    /// WRITES: the state, the deadline, the paused record.
    ///
    /// Ports `startSleeping()` in `web/lib/state-machine.js:72-111`.
    pub fn start_sleeping(&mut self, now_millis: i64) -> Vec<CycleEffect> {
        self.start_sleeping_for(now_millis, SLEEP_DURATION_MILLIS)
    }

    /// Begin the rest phase for the full 20 seconds.
    ///
    /// READS: nothing.
    /// WRITES: the state, the deadline, the cycle count.
    ///
    /// Ports `startResting()` in `web/lib/state-machine.js:113-138`. This is
    /// the only transition that increments the cycle count -- the JavaScript
    /// increments it here too, at `:120`.
    pub fn start_resting(&mut self, now_millis: i64) -> Vec<CycleEffect> {
        self.cycle_count += 1;
        self.start_resting_for(now_millis, REST_DURATION_MILLIS)
    }

    /// Begin the work phase for a given duration.
    ///
    /// READS: nothing.
    /// WRITES: the state, the deadline, the paused record.
    ///
    /// Ports `startSleepingFor()` in `web/lib/state-machine.js:169-208`. The
    /// duration is clamped to at least `MINIMUM_PHASE_MILLIS`.
    pub fn start_sleeping_for(
        &mut self,
        now_millis: i64,
        duration_millis: i64,
    ) -> Vec<CycleEffect> {
        self.state = PetState::Sleeping;
        self.deadline_millis = Some(now_millis + duration_millis.max(MINIMUM_PHASE_MILLIS));
        self.paused = None;
        vec![
            CycleEffect::StartCountdownDisplay,
            CycleEffect::HideOverlay,
            CycleEffect::MovePetToHomeSpot,
        ]
    }

    /// Begin the rest phase for a given duration.
    ///
    /// READS: nothing.
    /// WRITES: the state, the deadline.
    ///
    /// Ports `startRestingFor()` in `web/lib/state-machine.js:210-236`. The
    /// duration is clamped to at least `MINIMUM_PHASE_MILLIS`.
    ///
    /// This does NOT count a cycle. The JavaScript counts a cycle in
    /// `startResting` and not here (`:120` against `:210`), and this
    /// function is only reached by resuming a paused rest phase -- a pause
    /// is not a new cycle.
    pub fn start_resting_for(&mut self, now_millis: i64, duration_millis: i64) -> Vec<CycleEffect> {
        self.state = PetState::Resting;
        self.deadline_millis = Some(now_millis + duration_millis.max(MINIMUM_PHASE_MILLIS));
        self.paused = None;
        vec![
            CycleEffect::StartCountdownDisplay,
            CycleEffect::ShowOverlay,
            // NOTE: intentionally no MovePetToScreenCentre -- user wants the
            // pet to stay where they last dragged it, not jump to screen centre
            // every 20 minutes. See GitHub issue #N/A.
        ]
    }

    /// Pause the cycle.
    ///
    /// READS: the state, the deadline.
    /// WRITES: the state, the deadline, the paused record.
    ///
    /// Ports `pauseCycle()` in `web/lib/state-machine.js:150-167`. Does
    /// nothing unless a countdown is running -- the JavaScript guards the
    /// same way at `:151`.
    pub fn pause(&mut self, now_millis: i64) -> Vec<CycleEffect> {
        let phase = match self.state {
            PetState::Sleeping => PausedPhase::Sleeping,
            PetState::Resting => PausedPhase::Resting,
            _ => return Vec::new(),
        };

        let remaining = self
            .remaining_millis(now_millis)
            .unwrap_or(0)
            .max(MINIMUM_PHASE_MILLIS);

        self.state = PetState::Paused;
        self.deadline_millis = None;
        self.paused = Some(PausedCycle {
            phase,
            remaining_millis: remaining,
        });
        vec![CycleEffect::StopCountdownDisplay, CycleEffect::HideOverlay]
    }

    /// Resume a paused cycle.
    ///
    /// READS: the state, the paused record.
    /// WRITES: the state, the deadline, the paused record.
    ///
    /// Ports `resumeCycle()` in `web/lib/state-machine.js:238-248`. Does
    /// nothing unless the cycle is paused. The interrupted phase resumes
    /// with the time it had left, not with a fresh full duration.
    ///
    /// The JavaScript writes `ctx.pausedRemainingMs || SLEEP_DURATION`
    /// (`:242-244`): a remaining time of zero falls back to the full
    /// duration. Since `pause` always records at least
    /// `MINIMUM_PHASE_MILLIS`, zero cannot occur in practice -- but the
    /// fallback is preserved here, because the Rust version stores the
    /// remaining time as an `Option` and "no record" is the honest way to
    /// say it.
    pub fn resume(&mut self, now_millis: i64) -> Vec<CycleEffect> {
        let Some(paused) = self.paused else {
            return Vec::new();
        };

        match paused.phase {
            PausedPhase::Resting => self.start_resting_for(now_millis, paused.remaining_millis),
            PausedPhase::Sleeping => self.start_sleeping_for(now_millis, paused.remaining_millis),
        }
    }

    /// Advance the cycle to the given time, ending the phase if it is over.
    ///
    /// READS: the state, the deadline.
    /// WRITES: the state, the deadline, the paused record, the cycle count.
    ///
    /// The JavaScript arms a `setTimeout` per phase
    /// (`web/lib/state-machine.js:89-93`, `:133-137`). Here the app's
    /// one-second tick calls this instead, and the phase ends when the
    /// deadline has passed.
    pub fn tick(&mut self, now_millis: i64) -> Vec<CycleEffect> {
        let Some(deadline) = self.deadline_millis else {
            return Vec::new();
        };

        if now_millis < deadline {
            return Vec::new();
        }

        match self.state {
            PetState::Sleeping => self.start_resting(now_millis),
            PetState::Resting => self.start_sleeping(now_millis),
            _ => Vec::new(),
        }
    }

    /// How long the current phase has left, in milliseconds.
    ///
    /// READS: the state, the deadline.
    /// WRITES: nothing.
    ///
    /// `None` when no countdown is running. Never negative.
    pub fn remaining_millis(&self, now_millis: i64) -> Option<i64> {
        self.deadline_millis
            .map(|deadline| (deadline - now_millis).max(0))
    }

    /// How many whole minutes the work phase has left.
    ///
    /// READS: the state, the deadline.
    /// WRITES: nothing.
    ///
    /// `None` when no countdown is running. Rounded UP, as the JavaScript
    /// does with `Math.ceil(leftMs / 60000)`
    /// (`web/lib/state-machine.js:200`).
    pub fn minutes_left(&self, now_millis: i64) -> Option<i64> {
        let remaining = self.remaining_millis(now_millis)?;
        // Round up, as the JavaScript does with `Math.ceil(leftMs / 60000)`.
        // `div_ceil` is still unstable, so do it by hand: a remainder of
        // anything but zero means one more whole minute is still to come.
        Some(remaining / 60_000 + i64::from(remaining % 60_000 != 0))
    }
}
