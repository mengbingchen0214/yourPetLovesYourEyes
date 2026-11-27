//! The two windows the app owns: the pet, and the rest overlay.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The Electron version builds one `BrowserWindow` for the pet
//! (`main.js:67-96`) and one more for every display for the overlay
//! (`web/lib/overlay-manager.js:16-49`). Here the pet keeps its shape --
//! frameless, transparent, always on top, not resizable -- and the overlay
//! is ONE window instead of one per display. See [`overlay_window`] for why
//! that difference is unavoidable.

use plushie::prelude::*;

use crate::app::EyePet;

/// The id of the pet window.
pub const PET_WINDOW_ID: &str = "pet";

/// The id of the rest overlay window.
pub const OVERLAY_WINDOW_ID: &str = "overlay";

/// The pet window's width, in logical pixels.
///
/// The Electron window is 200 by 260 (`main.js:71-72`).
pub const PET_WIDTH: f32 = 200.0;

/// The pet window's height, in logical pixels.
///
/// The Electron window is 200 by 260 (`main.js:71-72`).
pub const PET_HEIGHT: f32 = 260.0;

/// The width the Electron version assumes when it places the pet.
///
/// The window itself is 200 by 260, but the placement arithmetic uses
/// 200 by 200 (`main.js:57-58`). The two disagree in the
/// Electron version; this port keeps the arithmetic as it is, so the pet
/// lands where users are used to seeing it.
pub const PLACEMENT_WIDTH: f32 = 200.0;

/// The height the Electron version assumes when it places the pet.
///
/// See [`PLACEMENT_WIDTH`] -- the arithmetic uses 200, the window is 260.
pub const PLACEMENT_HEIGHT: f32 = 200.0;

/// The pet window: a small, frameless, always-on-top transparent window.
///
/// READS: the model's saved position and visibility.
/// WRITES: nothing.
///
/// Ports the `BrowserWindow` options at `main.js:70-86`: `frame: false` and
/// `transparent: true` become `decorations(false)` and `transparent(true)`;
/// `alwaysOnTop: true` becomes `WindowLevel::AlwaysOnTop`; `resizable: false`
/// becomes `resizable(false)`.
pub fn pet_window(model: &EyePet) -> WindowBuilder {
    let mut builder = window(PET_WINDOW_ID)
        .title("护眼Pet - 眺眺蛙")
        .size(PET_WIDTH, PET_HEIGHT)
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
        .visible(model.view.pet_visible);

    if let Some(position) = model.config.saved_position {
        builder = builder.position(position.x as f32, position.y as f32);
    }

    builder
}

/// The rest overlay: a full-screen grey scrim over the display the pet is on.
///
/// READS: the model's pet position, so the overlay lands on the same display.
/// WRITES: nothing.
///
/// # Why one overlay and not one per display
///
/// The Electron version creates an overlay for every display
/// (`web/lib/overlay-manager.js:21`), sized and positioned to that display's
/// bounds. plushie has no way to enumerate displays: `Command::monitor_size`
/// reports the size of the display containing ONE window, and
/// `Command::system_info` carries no display geometry at all. The overlay is
/// therefore full-screen and positioned where the pet is, so it covers the
/// display the pet is on -- one display rather than all of them. That is a
/// documented difference from the Electron version, not an oversight.
///
/// The scrim itself is the same grey the Electron overlay uses:
/// `rgba(128, 128, 128, 0.55)` (`web/overlay.html:7-10`).
pub fn overlay_window(model: &EyePet) -> WindowBuilder {
    let mut builder = window(OVERLAY_WINDOW_ID)
        .title("护眼休息")
        .transparent(true)
        .decorations(false)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
        .fullscreen(true);

    // Full-screen lands on the display the window is on, so put the overlay
    // where the pet is.
    if let Some(position) = model.config.saved_position {
        builder = builder.position(position.x as f32, position.y as f32);
    }

    builder
}
