//! The domain layer: the pet's behaviour, with no GUI dependency.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! Everything here is pure logic. It knows nothing about plushie, about
//! windows, about the menu bar, or about the filesystem beyond reading and
//! writing one settings file. That separation is what lets the 20-minute
//! cycle be tested in microseconds rather than 20 minutes.
//!
//! The modules are:
//!
//! - [`state`] -- the four phases the pet can be in
//! - [`cycle`] -- the work/rest cycle and its transitions
//! - [`clock`] -- the time source, injected rather than read inline
//! - [`countdown`] -- formatting a remaining duration
//! - [`config`] -- the user's persisted settings

pub mod clock;
pub mod config;
pub mod countdown;
pub mod cycle;
pub mod state;

pub use clock::{Clock, FixedClock, SystemClock};
pub use config::{CONFIG_FILENAME, UserConfig, WindowPosition};
pub use countdown::format_remaining;
pub use cycle::{Cycle, CycleEffect, PausedCycle, PausedPhase};
pub use state::PetState;
