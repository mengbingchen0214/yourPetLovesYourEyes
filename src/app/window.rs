//! The two windows the app owns: the pet, and the rest overlay.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The Electron version builds one `BrowserWindow` for the pet
//! (`main.js:67-96`) and one more for every display for the overlay
//! (`web/lib/overlay-manager.js:16-49`). Here the pet is a **normal
//! window** -- a title bar, transparent content, always on top, not
//! resizable -- and the overlay is ONE window instead of one per display.
//! See [`overlay_window`] for why that difference is unavoidable, and
//! [`pet_window`] for why the pet window has a title bar.

use plushie::prelude::*;

use crate::app::{EyePet, MonitorSize};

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

/// The pet window: a small, always-on-top window with a title bar.
///
/// READS: the model's visibility, and whether a dialog is open.
/// WRITES: nothing.
///
/// Ports the `BrowserWindow` options at `main.js:70-86`: `alwaysOnTop: true`
/// becomes `WindowLevel::AlwaysOnTop`; `resizable: false` becomes
/// `resizable(false)`. The Electron window was frameless and transparent;
/// this one is a **normal window** -- see below.
///
/// # Why the pet window has a title bar
///
/// The Electron version is frameless (`frame: false`) and transparent
/// (`transparent: true`), and the pet is dragged by hand: the page listens
/// for `mousedown` on `#pet-container` and moves the window with
/// `win.setPosition` (`web/index.html:340-355`, `main.js:283-305`).
///
/// plushie cannot do that. The obvious way to ask for a native drag is
/// `Command::drag_window`, but on macOS it is
/// `NSWindow.performWindowDragWithEvent(currentEvent)`, and `currentEvent`
/// is only set while a mouse event is being dispatched. iced queues every
/// window action and runs it **after** the event that caused it has
/// finished, so by then `currentEvent` is `nil` and the call gives up
/// silently. Writing the drag by hand is possible -- it was done that way
/// once -- but it needs the cursor's position in the window system's
/// coordinates, and `NSEvent.mouseLocation` counts from the bottom of the
/// screen in points while the window system counts from the top. Getting
/// that conversion right means knowing the scale factor, and a mistake
/// there is invisible until the pet lands somewhere strange.
///
/// A window with a title bar needs none of that: macOS drags it, keeps it
/// on the right screen, and puts the cursor back where it was. So the pet
/// window is a normal window now, and the hand-written drag is gone.
///
/// # The buttons are taken away
///
/// A normal window has three buttons. The pet is not an app the user
/// should close by accident, so `closeable(false)` and `minimizable(false)`
/// remove the red and yellow ones outright (on macOS they leave the window
/// style mask, so the buttons are not even drawn), and `resizable(false)`
/// greys the green one out.
///
/// # The content is still transparent
///
/// `transparent(true)` is kept, so the pet still floats over the desktop
/// instead of sitting in an opaque box. Only the frame around it changed.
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
/// # The pet is always on top, even while a dialog is open
///
/// The pet must never be buried -- not under another app's window, and
/// certainly not under the full-screen rest overlay. The overlay is
/// `AlwaysOnTop` and covers the whole display; if the pet is ever dropped
/// to `Normal` it disappears behind that overlay and cannot be reached.
///
/// Dialogs are `AlwaysOnTop` too, so they sit at the same level as the pet.
/// A window created later is above one created earlier at the same level,
/// and dialogs are opened after the pet, so they still appear on top.
///
/// The level therefore must **not** depend on `model.dialog`. Changing it
/// would change a window property, which sends an update -- and the
/// renderer's decoration bug (see [`overlay_window`]) would add a title bar
/// to the pet on that update. A constant level also keeps the pet visible
/// when the update dialog opens by itself on launch.
pub fn pet_window(model: &EyePet) -> WindowBuilder {
    window(PET_WINDOW_ID)
        .title("护眼Pet - 眺眺蛙")
        .width(PET_WIDTH)
        .height(PET_HEIGHT)
        .decorations(true)
        .transparent(true)
        .resizable(false)
        .closeable(false)
        .minimizable(false)
        .level(pet_level())
        .visible(model.view.pet_visible)
}

/// The pet's window level, always.
///
/// A pure function so the "never step aside" rule is testable without a
/// window server. It deliberately takes no argument: there is no state in
/// which the pet should leave the top level.
pub(crate) fn pet_level() -> WindowLevel {
    WindowLevel::AlwaysOnTop
}

/// The rest overlay: a full-screen grey scrim over the display.
///
/// READS: the model's visibility, and the size of the display.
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
///
/// # The overlay is hidden with `visible`, not by an empty content
///
/// The window is in the view list for the app's whole life, but `visible`
/// follows the rest phase. plushie maps `visible: false` to
/// `window::Mode::Hidden`, which really hides the window (measured: 0x0 and
/// off-screen while the pet works) instead of leaving a full-screen
/// always-on-top pane over the desktop. When the rest phase arrives the
/// same window becomes visible at 1280x800, with no title bar.
///
/// An earlier version kept this window permanently visible with empty
/// content, to avoid changing a property. That was wrong: it put a
/// full-screen layer-3 window on the desktop from launch, which buried
/// the pet and swallowed the screen. Measured again with `visible` wired
/// up: toggling it does **not** grow a title bar, so there is no need for
/// that workaround.
///
/// # The window stays in the list even while hidden
///
/// plushie puts more than one window in a synthetic container and prefixes
/// their ids with it: with only the pet the id is `pet`, with the overlay
/// present it is `root/pet`. A changed id means the window is closed and
/// opened again, and a reopened window lands in the middle of the screen.
/// Keeping the window in the list at all times -- hidden rather than
/// removed -- keeps those ids stable, so the pet is never rebuilt or moved
/// when the rest phase starts (SPEC 2.1). Hiding a window is not the same
/// as taking it out of the view.
/// The overlay's size, in logical pixels.
///
/// READS: the primary display's size, if it was read at startup.
/// WRITES: nothing.
///
/// The display's size when it is known; a size big enough to cover any
/// screen otherwise. This is called once, when the window is built. It
/// must never be called again for an already-open window: a size change
/// is a property change, and that would grow a title bar.
pub(crate) fn overlay_size(monitor: Option<MonitorSize>) -> (f32, f32) {
    monitor
        .map(|m| (m.width, m.height))
        .unwrap_or((1920.0, 1080.0))
}

pub fn overlay_window(model: &EyePet) -> WindowBuilder {
    let (width, height) = overlay_size(model.monitor);
    window(OVERLAY_WINDOW_ID)
        .title("护眼休息")
        .width(width)
        .height(height)
        .transparent(true)
        .decorations(false)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
        .visible(model.view.overlay_visible)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The overlay covers exactly the display it was given.
    #[test]
    fn the_overlay_is_the_size_of_the_display() {
        assert_eq!(
            overlay_size(Some(MonitorSize {
                width: 1280.0,
                height: 800.0
            })),
            (1280.0, 800.0)
        );
    }

    /// With no display to ask, the fallback is still big enough to cover
    /// the screen. It is a named size, not a fabricated default.
    #[test]
    fn the_fallback_covers_a_large_display() {
        let (width, height) = overlay_size(None);
        assert!(width >= 1920.0 && height >= 1080.0);
    }

    /// The pet must never leave the top level. Dropping it to Normal while
    /// a dialog is open put it behind the full-screen overlay, where it
    /// vanished and could not be dragged back.
    #[test]
    fn the_pet_is_always_on_top() {
        assert!(matches!(pet_level(), WindowLevel::AlwaysOnTop));
    }
}
