//! The pet's state: a closed set of the four states the pet can be in.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! Ports `web/lib/constants.js`'s `STATE` map. The JavaScript version uses
//! string values (`"greeting"`, `"sleeping"`, ...) as a wire-ish encoding;
//! the Rust version uses type constructors, so an impossible state such as
//! "sleeping but with no deadline" cannot be spelled.

/// The state the pet is in.
///
/// READS: nothing -- it is the leaf of the domain.
/// WRITES: nothing -- transitions live in `domain::cycle`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PetState {
    /// Just launched, showing the greeting. Not counting down.
    Greeting,
    /// Working: the 20-minute countdown to the next rest is running.
    Sleeping,
    /// Resting: the 20-second reminder is showing.
    Resting,
    /// A cycle was paused. Counting down is suspended.
    Paused,
}

impl PetState {
    /// Whether a countdown is currently running.
    ///
    /// READS: the state itself.
    /// WRITES: nothing.
    ///
    /// True for `Sleeping` and `Resting` only. The Electron version spells
    /// this as two `===` comparisons in two places
    /// (`web/lib/tray-manager.js:36-41` and `web/lib/state-machine.js:151-158`);
    /// this is the one named predicate both of those places mean.
    pub fn is_counting_down(&self) -> bool {
        matches!(self, PetState::Sleeping | PetState::Resting)
    }

    /// The text shown in place of a countdown number.
    ///
    /// READS: the state itself.
    /// WRITES: nothing.
    ///
    /// The Electron menu shows a number while a countdown runs, and words
    /// otherwise: `倒计时: 已暂停` when paused, `倒计时: --:--` in any other
    /// case with no number to show (`web/lib/tray-manager.js:30-42`). This
    /// returns those words; the number comes from
    /// `domain::countdown::format_remaining`.
    pub fn label(&self) -> &'static str {
        match self {
            PetState::Paused => "已暂停",
            _ => "--:--",
        }
    }
}
