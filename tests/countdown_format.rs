//! Behaviour tests for the countdown formatter.
//!
//! Implements `.planning/phases/05-plushie-rust/05-02-PLAN.md`.
//!
//! Ports the behaviour of `formatRemaining()` in `web/lib/tray-manager.js:23-28`.
//! The expectations are written as literals rather than derived from the
//! implementation's own constants, so a wrong constant fails the test
//! instead of being self-consistent.

use eyepet::domain::format_remaining;

#[test]
fn zero_reads_as_zero_zero() {
    assert_eq!(format_remaining(0), "00:00");
}

#[test]
fn one_second_reads_as_zero_one() {
    assert_eq!(format_remaining(1_000), "00:01");
}

#[test]
fn sixty_one_seconds_reads_as_one_oh_one() {
    assert_eq!(format_remaining(61_000), "01:01");
}

#[test]
fn twenty_minutes_reads_as_twenty_oh_zero() {
    assert_eq!(format_remaining(20 * 60 * 1_000), "20:00");
}

/// A partial second rounds UP, because the JavaScript uses
/// `Math.ceil(ms / 1000)`. A user should never see the countdown jump to
/// zero a second early.
#[test]
fn a_partial_second_rounds_up() {
    assert_eq!(format_remaining(1_500), "00:02");
    assert_eq!(format_remaining(1), "00:01");
}

/// A negative duration -- a deadline that has just passed -- reads as zero,
/// not as a negative time.
#[test]
fn a_negative_duration_reads_as_zero() {
    assert_eq!(format_remaining(-1), "00:00");
    assert_eq!(format_remaining(-100_000), "00:00");
}

/// Both parts are padded to two digits, so the minutes part does not jump
/// from one digit to two without a leading zero.
#[test]
fn both_parts_are_padded_to_two_digits() {
    assert_eq!(format_remaining(9 * 60 * 1_000 + 9 * 1_000), "09:09");
    assert_eq!(format_remaining(5_000), "00:05");
    assert_eq!(format_remaining(60_000), "01:00");
}
