//! The size of the screen the app is on.
//!
//! # Why macOS is asked directly
//!
//! plushie can report the size of the display a window is on, but only
//! for a window that already exists, and the answer arrives later. The
//! rest overlay needs the size of the screen *before* it is created,
//! because a window that is resized after it has been opened comes back
//! with a title bar it never asked for -- plushie forgets that a window
//! is frameless when its `Opened` event comes, and puts the title bar
//! back on the next update. See [`crate::app::window::overlay_window`].
//!
//! macOS knows the size of every screen, so the primary one is asked
//! directly. `CGDisplayBounds` answers in the same units the window
//! system uses -- logical points, with the origin at the top left --
//! which is what `Command::move_window` takes.

use objc2_core_graphics::{CGDisplayBounds, CGMainDisplayID};

/// The size of the primary display, in logical pixels.
///
/// READS: the display's bounds.
/// WRITES: nothing.
///
/// Returns `None` when the size cannot be read -- a machine with no
/// display has none -- so the caller can fall back to a size that covers
/// any screen.
pub fn primary_display_size() -> Option<(f32, f32)> {
    let bounds = CGDisplayBounds(CGMainDisplayID());
    let (width, height) = (bounds.size.width, bounds.size.height);

    if width <= 0.0 || height <= 0.0 {
        return None;
    }

    Some((width as f32, height as f32))
}
