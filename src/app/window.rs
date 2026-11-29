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

/// How far above the screen the overlay window's title bar is parked.
///
/// The overlay has a title bar on purpose: plushie's renderer remembers a
/// window's decoration state incorrectly when the window opens, so a window
/// created without a title bar gets one added on its first update. That would
/// cover the top of the screen. With a title bar from the start the desired
/// and remembered states agree and nothing ever toggles.
///
/// Moving the frame up by this much puts the title bar off screen. Any value
/// larger than macOS's title bar height works; 64 comfortably covers the
/// 32pt measured on macOS 15. The overlay's content is made this much taller
/// to compensate, so it still covers the whole screen.
pub const OVERLAY_TITLE_BAR_OFFSET: f32 = 64.0;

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
/// # The pet steps aside when a dialog is open
///
/// The pet stays on top of everything, so that it is never buried under
/// another app's window. A dialog has to be above the pet, though, or it
/// would open behind it -- the update dialog opens by itself on launch,
/// while the pet is already on screen.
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
        .decorations(true)
        .transparent(true)
        .resizable(false)
        .closeable(false)
        .minimizable(false)
        .level(level)
        .visible(model.view.pet_visible)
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
/// # The title bar lives above the screen
///
/// plushie's renderer forgets a window's decoration state when the window
/// opens: `Message::WindowOpened` re-inserts the window with a default state
/// of "decorated", and the first prop update then toggles decorations back
/// on. A window created with `decorations(false)` therefore grows a title bar
/// later. On a full-screen scrim that title bar would cover the top of the
/// screen.
///
/// Creating the overlay **with** a title bar keeps the renderer's desired and
/// remembered states the same, so no update ever toggles it. The frame is
/// then moved up by [`OVERLAY_TITLE_BAR_OFFSET`], which puts the title bar
/// entirely above the screen; the content is made that much taller so it
/// still starts at y=0 and covers the display. See
/// [`crate::app::EyePet::on_window_opened`].
///
/// # The overlay is always there
///
/// The window is created when the app starts and is shown and hidden with
/// its `visible` property, rather than being created and closed each time
/// the rest phase comes and goes.
///
/// The reason is the window ids. plushie puts more than one window in a
/// synthetic container and prefixes their ids with it, so with only the
/// pet window the id is `pet`, and with the overlay as well it is
/// `root/pet`. A window whose id changes is a window that is closed and
/// opened again, and a window that is opened again lands in the middle of
/// the screen. Keeping the number of windows the same keeps the ids the
/// same -- and the pet must not be moved when the rest phase starts
/// (SPEC 2.1).
pub fn overlay_window(model: &EyePet) -> WindowBuilder {
    let (width, height) = model
        .monitor
        .map(|m| (m.width, m.height))
        .unwrap_or((1920.0, 1080.0));
    window(OVERLAY_WINDOW_ID)
        .title("护眼休息")
        .width(width)
        .height(height + OVERLAY_TITLE_BAR_OFFSET)
        .transparent(true)
        .decorations(true)
        .resizable(false)
        .level(WindowLevel::AlwaysOnTop)
        .visible(model.view.overlay_visible)
}
