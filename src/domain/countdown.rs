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
    todo!()
}
