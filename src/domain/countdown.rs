//! Formatting a remaining duration for display.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! Ports `formatRemaining()` in `web/lib/tray-manager.js:23-28`.

/// Format a remaining duration as `mm:ss`.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Both parts are zero-padded to two digits. A negative duration is
/// formatted as `00:00` rather than a negative time. A duration with a
/// partial second is rounded UP, so 1500ms reads as `00:02` -- the
/// JavaScript uses `Math.ceil(ms / 1000)`
/// (`web/lib/tray-manager.js:24`), and the same rounding appears in the
/// menu bar title.
pub fn format_remaining(millis: i64) -> String {
    let clamped = millis.max(0);
    // `div_ceil` is still unstable, so round up by hand: a remainder of
    // anything but zero means one more whole second is still to come.
    let total_seconds = clamped / 1_000 + i64::from(clamped % 1_000 != 0);
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;
    format!("{minutes:02}:{seconds:02}")
}
