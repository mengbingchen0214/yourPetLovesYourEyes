//! Behaviour tests for the work/rest cycle.
//!
//! Implements `.planning/phases/05-plushie-rust/05-02-PLAN.md`.
//!
//! Ports the behaviour of `web/lib/state-machine.js`. Time is supplied by
//! the caller, so the 20-minute cycle is exercised in microseconds --
//! nothing here waits.

use eyepet::domain::cycle::{Cycle, CycleEffect, PausedPhase};
use eyepet::domain::state::PetState;

/// The starting instant every test uses. An arbitrary but fixed moment, so
/// that the expected deadlines are readable literals.
const NOW: i64 = 1_700_000_000_000;

/// The full work phase, in milliseconds.
const SLEEP: i64 = 20 * 60 * 1_000;

/// The full rest phase, in milliseconds.
const REST: i64 = 20 * 1_000;

/// A cycle in its starting state, as the app creates it.
fn new_cycle() -> Cycle {
    let mut cycle = Cycle::new();
    cycle.start_greeting();
    cycle
}

/// The effects as a set, so that reordering inside the implementation does
/// not break the test.
fn effects_of(effects: &[CycleEffect]) -> Vec<CycleEffect> {
    let mut sorted = effects.to_vec();
    sorted.sort_by_key(|effect| format!("{effect:?}"));
    sorted
}

#[test]
fn a_new_cycle_starts_in_the_greeting_state() {
    let cycle = Cycle::new();
    assert_eq!(cycle.state(), PetState::Greeting);
    assert_eq!(cycle.count(), 0);
}

#[test]
fn starting_sleeping_sets_the_full_work_deadline() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);

    assert_eq!(cycle.state(), PetState::Sleeping);
    assert_eq!(cycle.remaining_millis(NOW), Some(SLEEP));
    assert_eq!(cycle.remaining_millis(NOW + 1_000), Some(SLEEP - 1_000));
}

#[test]
fn starting_sleeping_hides_the_overlay_and_moves_the_pet_home() {
    let mut cycle = new_cycle();
    let effects = cycle.start_sleeping(NOW);

    assert!(effects.contains(&CycleEffect::HideOverlay));
    assert!(effects.contains(&CycleEffect::MovePetToHomeSpot));
    assert!(effects.contains(&CycleEffect::StartCountdownDisplay));
}

#[test]
fn starting_resting_sets_the_rest_deadline_and_counts_the_cycle() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.start_resting(NOW);

    assert_eq!(cycle.state(), PetState::Resting);
    assert_eq!(cycle.count(), 1);
    assert_eq!(cycle.remaining_millis(NOW), Some(REST));
}

#[test]
fn starting_resting_shows_the_overlay() {
    let mut cycle = new_cycle();
    let effects = cycle.start_resting(NOW);

    assert!(effects.contains(&CycleEffect::ShowOverlay));
    // Intentionally no MovePetToScreenCentre -- the pet should stay where
    // the user dragged it, not jump to screen centre every 20 minutes.
    assert!(!effects.contains(&CycleEffect::MovePetToScreenCentre));
}

#[test]
fn starting_a_rest_for_a_given_duration_does_not_count_the_cycle() {
    // The JavaScript counts a cycle in `startResting` -- the automatic
    // work-to-rest transition -- and NOT in `startRestingFor`
    // (`web/lib/state-machine.js:120` against `:210`). The `_for` variant
    // is only reached by resuming a paused rest phase, and a pause must
    // not count as a whole new cycle.
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.start_resting_for(NOW, REST);

    assert_eq!(cycle.count(), 0);
}

#[test]
fn resuming_a_paused_rest_phase_does_not_count_another_cycle() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.start_resting(NOW);
    cycle.pause(NOW + 5_000);
    cycle.resume(NOW + 5_000);

    assert_eq!(cycle.state(), PetState::Resting);
    assert_eq!(cycle.count(), 1);
}

#[test]
fn the_greeting_does_not_reset_the_cycle_count() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.start_resting(NOW);
    cycle.start_greeting();

    assert_eq!(cycle.state(), PetState::Greeting);
    assert_eq!(cycle.count(), 1);
}

#[test]
fn the_greeting_stops_the_countdown_display() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    let effects = cycle.start_greeting();

    assert!(effects.contains(&CycleEffect::StopCountdownDisplay));
    assert!(effects.contains(&CycleEffect::HideOverlay));
}

#[test]
fn pausing_records_what_was_interrupted_and_how_much_was_left() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    let effects = cycle.pause(NOW + 60_000);

    assert_eq!(cycle.state(), PetState::Paused);
    assert_eq!(cycle.remaining_millis(NOW + 60_000), None);
    assert!(effects.contains(&CycleEffect::StopCountdownDisplay));
    assert!(effects.contains(&CycleEffect::HideOverlay));
}

#[test]
fn pausing_while_greeting_does_nothing() {
    let mut cycle = new_cycle();
    let effects = cycle.pause(NOW);

    assert_eq!(cycle.state(), PetState::Greeting);
    assert!(effects.is_empty());
}

#[test]
fn resuming_after_a_work_phase_pause_restores_the_work_phase() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.pause(NOW + 60_000);
    cycle.resume(NOW + 60_000);

    assert_eq!(cycle.state(), PetState::Sleeping);
}

#[test]
fn resuming_restores_the_time_that_was_left_not_a_full_phase() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.pause(NOW + 60_000);
    cycle.resume(NOW + 60_000);

    // 19 minutes were left when it was paused, not a fresh 20.
    assert_eq!(cycle.remaining_millis(NOW + 60_000), Some(SLEEP - 60_000));
}

#[test]
fn resuming_after_a_rest_phase_pause_restores_the_rest_phase() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.start_resting(NOW);
    cycle.pause(NOW + 5_000);
    cycle.resume(NOW + 5_000);

    assert_eq!(cycle.state(), PetState::Resting);
    assert_eq!(cycle.remaining_millis(NOW + 5_000), Some(REST - 5_000));
}

#[test]
fn resuming_when_not_paused_does_nothing() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    let effects = cycle.resume(NOW);

    assert_eq!(cycle.state(), PetState::Sleeping);
    assert!(effects.is_empty());
}

#[test]
fn the_work_phase_ends_when_its_deadline_passes() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);

    let effects = cycle.tick(NOW + SLEEP);

    assert_eq!(cycle.state(), PetState::Resting);
    assert_eq!(cycle.count(), 1);
    assert!(effects.contains(&CycleEffect::ShowOverlay));
}

#[test]
fn the_rest_phase_ends_when_its_deadline_passes() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.tick(NOW + SLEEP);
    let effects = cycle.tick(NOW + SLEEP + REST);

    assert_eq!(cycle.state(), PetState::Sleeping);
    assert_eq!(cycle.count(), 1);
    assert!(effects.contains(&CycleEffect::HideOverlay));
}

#[test]
fn a_tick_before_the_deadline_changes_nothing() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    let effects = cycle.tick(NOW + 1_000);

    assert_eq!(cycle.state(), PetState::Sleeping);
    assert!(effects.is_empty());
}

#[test]
fn a_tick_in_the_greeting_changes_nothing() {
    let mut cycle = new_cycle();
    let effects = cycle.tick(NOW + SLEEP * 10);

    assert_eq!(cycle.state(), PetState::Greeting);
    assert!(effects.is_empty());
}

#[test]
fn a_paused_cycle_does_not_advance_on_a_tick() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.pause(NOW);
    let effects = cycle.tick(NOW + SLEEP * 2);

    assert_eq!(cycle.state(), PetState::Paused);
    assert!(effects.is_empty());
}

#[test]
fn minutes_left_counts_down_from_twenty() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);

    assert_eq!(cycle.minutes_left(NOW), Some(20));
    assert_eq!(cycle.minutes_left(NOW + 60_000), Some(19));
    assert_eq!(cycle.minutes_left(NOW + 19 * 60_000), Some(1));
}

#[test]
fn minutes_left_is_absent_when_not_counting_down() {
    let cycle = new_cycle();
    assert_eq!(cycle.minutes_left(NOW), None);
}

#[test]
fn remaining_millis_never_goes_negative() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);

    assert_eq!(cycle.remaining_millis(NOW + SLEEP + 10_000), Some(0));
}

#[test]
fn a_short_phase_is_never_shorter_than_a_second() {
    let mut cycle = new_cycle();
    cycle.start_sleeping_for(NOW, 0);

    assert_eq!(cycle.remaining_millis(NOW), Some(1_000));
}

#[test]
fn a_full_cycle_counts_up_once_per_rest() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.tick(NOW + SLEEP);
    assert_eq!(cycle.count(), 1);
    cycle.tick(NOW + SLEEP + REST);
    cycle.tick(NOW + SLEEP + REST + SLEEP);
    assert_eq!(cycle.count(), 2);
}

/// The paused phase is a closed set of the two counting phases, so the
/// domain can say which one a pause interrupted.
#[test]
fn a_pause_records_which_phase_it_interrupted() {
    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.pause(NOW);

    assert_eq!(cycle.paused_phase(), Some(PausedPhase::Sleeping));

    let mut cycle = new_cycle();
    cycle.start_sleeping(NOW);
    cycle.start_resting(NOW);
    cycle.pause(NOW);

    assert_eq!(cycle.paused_phase(), Some(PausedPhase::Resting));
}

#[test]
fn there_is_no_paused_phase_when_not_paused() {
    let cycle = new_cycle();
    assert_eq!(cycle.paused_phase(), None);
}

/// The effects are compared as a set, so a change in their order inside the
/// implementation is not a behaviour change.
#[test]
fn starting_sleeping_produces_the_same_effects_every_time() {
    let mut cycle = new_cycle();
    let first = cycle.start_sleeping(NOW);
    let mut other = new_cycle();
    let second = other.start_sleeping(NOW);

    assert_eq!(effects_of(&first), effects_of(&second));
}
