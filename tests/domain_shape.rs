//! Stage-1 shape tests for the domain layer.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! These tests contain NO assertions and call NO `todo!` body. Each one
//! binds a function to an explicitly annotated type. If a signature drifts
//! from the design, the compiler rejects this file -- that IS the test at
//! this stage.
//!
//! A test that called a `todo!` body would go red for the wrong reason: the
//! red must mean "the design was violated", never "the body is unwritten".

use eyepet::domain::clock::{Clock, FixedClock, SystemClock};
use eyepet::domain::config::{UserConfig, WindowPosition};
use eyepet::domain::countdown::format_remaining;
use eyepet::domain::cycle::{Cycle, CycleEffect, PausedPhase};
use eyepet::domain::state::PetState;

/// The design holds that a cycle transition reads the time and returns the
/// effects it wants performed.
#[test]
fn cycle_transitions_read_time_and_return_effects() {
    let _: fn(&mut Cycle, i64) -> Vec<CycleEffect> = Cycle::start_sleeping;
    let _: fn(&mut Cycle, i64) -> Vec<CycleEffect> = Cycle::start_resting;
    let _: fn(&mut Cycle, i64, i64) -> Vec<CycleEffect> = Cycle::start_sleeping_for;
    let _: fn(&mut Cycle, i64, i64) -> Vec<CycleEffect> = Cycle::start_resting_for;
    let _: fn(&mut Cycle, i64) -> Vec<CycleEffect> = Cycle::pause;
    let _: fn(&mut Cycle, i64) -> Vec<CycleEffect> = Cycle::resume;
    let _: fn(&mut Cycle, i64) -> Vec<CycleEffect> = Cycle::tick;
}

/// The design holds that starting the greeting needs no time and performs no
/// timed work.
#[test]
fn greeting_needs_no_time() {
    let _: fn(&mut Cycle) -> Vec<CycleEffect> = Cycle::start_greeting;
}

/// The design holds that the cycle's queries are pure reads.
#[test]
fn cycle_queries_are_pure_reads() {
    let _: fn(&Cycle) -> PetState = Cycle::state;
    let _: fn(&Cycle) -> u32 = Cycle::count;
    let _: fn(&Cycle, i64) -> Option<i64> = Cycle::remaining_millis;
    let _: fn(&Cycle, i64) -> Option<i64> = Cycle::minutes_left;
}

/// The design holds that the phase a pause interrupted is one of the two
/// counting phases, and never the greeting.
#[test]
fn only_counting_phases_can_be_paused() {
    let _sleeping: PausedPhase = PausedPhase::Sleeping;
    let _resting: PausedPhase = PausedPhase::Resting;
}

/// The design holds that a state answers whether it is counting down and
/// what to call it.
#[test]
fn state_answers_its_two_questions() {
    let _: fn(&PetState) -> bool = PetState::is_counting_down;
    let _: fn(&PetState) -> &'static str = PetState::label;
}

/// The design holds that the clock is a trait, so time is injected rather
/// than read from inside the domain.
#[test]
fn time_is_injected_through_a_trait() {
    let _: fn(&SystemClock) -> i64 = SystemClock::now_millis;
    let _: fn(&FixedClock) -> i64 = FixedClock::now_millis;
    let _: fn(&mut FixedClock, i64) = FixedClock::advance;
    let _: fn(&mut FixedClock, i64) = FixedClock::set;
}

/// The design holds that a fixed clock starts at a known instant and can be
/// moved both relatively and absolutely.
#[test]
fn a_fixed_clock_can_be_moved_deliberately() {
    let _: fn(i64) -> FixedClock = FixedClock::starting_at;
}

/// The design holds that the countdown formatter takes a duration and
/// produces a string.
#[test]
fn the_countdown_formatter_takes_a_duration() {
    let _: fn(i64) -> String = format_remaining;
}

/// The design holds that the settings are read from and written to a path.
#[test]
fn settings_are_read_from_and_written_to_a_path() {
    let _: fn(&std::path::Path) -> UserConfig = eyepet::domain::config::load;
    let _: fn(&std::path::Path, &UserConfig) -> Result<(), String> = eyepet::domain::config::save;
}

/// The design holds that a window position is stored and restored as a unit.
#[test]
fn a_window_position_is_one_value() {
    let _position: WindowPosition = WindowPosition { x: 0.0, y: 0.0 };
}
