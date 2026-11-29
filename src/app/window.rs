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
/// READS: the model's visibility.
/// WRITES: nothing.
///
/// Ports the `BrowserWindow` options at `main.js:70-86`: `frame: false` and
/// `transparent: true` become `decorations(false)` and `transparent(true)`;
/// `alwaysOnTop: true` becomes `WindowLevel::AlwaysOnTop`; `resizable: false`
/// becomes `resizable(false)`.
///
/// # The size is set with `width` and `height`, not `size`
///
/// The builder has both. The renderer reads the window's size out of the
/// `width` and `height` properties and falls back to 800 by 600 when they
/// are missing -- the `size` property is not read at all. So `size` would
/// leave the pet in an 800 by 600 window.
///
/// # The position is not set here
///
/// The builder's `position` writes a two-number array, but the renderer
/// understands a position only as the string `"centered"` or as an object
/// with `x` and `y` in it. An array is ignored, and the window opens in the
/// middle of the screen. The pet is put where it belongs with
/// `Command::move_window` once the window has opened -- see
/// [`crate::app::EyePet::on_window_opened`].
///
/// # The pet steps aside when a dialog is open
///
/// The pet stays on top of everything, so that it is never buried under
/// another app's window. A dialog has to be above the pet, though, or it
/// would open behind it -- the pet is only 200 by 260, and it sits right
/// in the middle of the screen once the work phase starts.
///
/// plushie has no parent-and-child relationship between windows, so the
/// Electron version's trick cannot be copied: there, the dialog is made
/// with `parent: win` (`main.js:214`), and a child window floats above
/// its parent. Here the pet drops to the ordinary level while a dialog
/// is open, and comes back up when the dialog goes.
pub fn pet_window(model: &EyePet) -> WindowBuilder {
    let level = if model.dialog.is_some() {
        WindowLevel::Normal
    } else {
        WindowLevel::AlwaysOnTop
    };

    window(PET_WINDOW_ID)
        .title("护眼Pet - 眺眺蛙")
        .width(PET_WIDTH)
        .height(PET_HEIGHT)
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .level(level)
        .visible(model.view.pet_visible)
}

/// The rest overlay: a full-screen grey scrim over the display.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// # Why one overlay, and why it covers the primary display
///
/// The Electron version creates an overlay for every display
/// (`web/lib/overlay-manager.js:21`), sized and positioned to that display's
/// bounds. plushie has no way to enumerate displays: `Command::monitor_size`
/// reports the size of the display containing ONE window, and
/// `Command::system_info` carries no display geometry at all. A full-screen
/// window therefore covers the display it opens on -- the primary one. On a
/// machine with one display, which is the usual case, that is exactly the
/// Electron behaviour. On a machine with several, the overlay covers the
/// primary display rather than the one the pet is on. That is a documented
/// difference, not an oversight.
///
/// The scrim itself is the same grey the Electron overlay uses:
/// `rgba(128, 128, 128, 0.55)` (`web/overlay.html:7-10`).
pub fn overlay_window(model: &EyePet) -> WindowBuilder {
    let (width, height) = model
        .monitor
        .map(|m| (m.width, m.height))
        .unwrap_or((1920.0, 1080.0));
    window(OVERLAY_WINDOW_ID)
        .title("护眼休息")
        .width(width)
        .height(height)
        .transparent(true)
        .decorations(false)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
}
