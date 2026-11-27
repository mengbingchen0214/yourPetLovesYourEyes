//! Dragging the pet around the screen.
//!
//! Implements `.planning/phases/05-plushie-rust/05-05-PLAN.md`.
//!
//! # Why the pet is dragged by hand
//!
//! The obvious thing to do is to ask the window system to start a native
//! drag: `Command::drag_window`. It cannot work here, and the reason is
//! worth writing down.
//!
//! On macOS the native drag is
//! `NSWindow.performWindowDragWithEvent(currentEvent)`, and `currentEvent`
//! is only set while a mouse event is being dispatched. iced puts every
//! window action in a queue and runs it **after** the event that caused it
//! has finished (`iced_winit`'s event loop: "Defer all window actions to
//! avoid compositor race conditions while redrawing"). By then
//! `currentEvent` is `nil`, so winit's `drag_window` gives up and returns
//! `Err(ExternalError::Ignored)` -- silently, with nothing on screen to
//! show that it happened.
//!
//! So the drag is done by hand, the way the Electron version does it
//! (`web/index.html:340-355` and `main.js:283-305`): remember where the
//! cursor is in relation to the window when the button goes down, and
//! move the window so that the cursor stays in the same place in it.
//!
//! # The two coordinate systems
//!
//! The cursor is read with `NSEvent::mouseLocation`, whose origin is at
//! the **bottom left** of the screen. The window system works in the
//! opposite convention, with the origin at the **top left** -- that is
//! what `Command::move_window` takes and what the window's own `Moved`
//! event reports. [`cursor`] converts the cursor into the window's
//! system, so the two can be compared.

use objc2_app_kit::NSEvent;
use objc2_core_graphics::{CGDisplayPixelsHigh, CGMainDisplayID};

/// A drag in progress.
///
/// The offset between the cursor and the window is kept, rather than the
/// cursor's own position, so that the window does not jump when the drag
/// starts and no error builds up over a long drag.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    /// How far the cursor is to the right of the window's left edge.
    pub right: f64,

    /// How far the cursor is below the window's top edge.
    pub below: f64,
}

impl Drag {
    /// Start a drag.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    ///
    /// `cursor` is the cursor's position and `window` the window's top
    /// left corner, both in the window system's coordinates.
    pub fn start(cursor: (f64, f64), window: (f64, f64)) -> Self {
        Drag {
            right: cursor.0 - window.0,
            below: cursor.1 - window.1,
        }
    }

    /// Where the window's top left corner belongs while the cursor is
    /// where it is now.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    pub fn destination(&self, cursor: (f64, f64)) -> (f32, f32) {
        (
            (cursor.0 - self.right) as f32,
            (cursor.1 - self.below) as f32,
        )
    }
}

/// The cursor's position, in the window system's coordinates.
///
/// READS: the mouse position and the height of the screen.
/// WRITES: nothing.
///
/// `NSEvent` counts from the bottom of the screen and the window system
/// counts from the top, so the y is turned over on the way. The screen's
/// height is measured with the same call that the `tray-menu` crate uses,
/// so the two agree on how big the screen is.
pub fn cursor() -> (f64, f64) {
    let mouse = NSEvent::mouseLocation();
    let screen_height = CGDisplayPixelsHigh(CGMainDisplayID()) as f64;

    (mouse.x, screen_height - mouse.y)
}

/// Whether the left mouse button is being held down.
///
/// READS: the mouse buttons that are down.
/// WRITES: nothing.
///
/// The drag ends when the button comes up. The button's own release
/// event cannot be relied on for that: if the cursor has left the pet
/// window by then, the window never hears about it.
pub fn button_is_down() -> bool {
    NSEvent::pressedMouseButtons() & 1 != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drag_keeps_the_cursor_where_it_was_in_the_window() {
        let drag = Drag::start((150.0, 250.0), (100.0, 200.0));

        assert_eq!(drag.right, 50.0);
        assert_eq!(drag.below, 50.0);
    }

    #[test]
    fn the_window_follows_the_cursor() {
        let drag = Drag::start((150.0, 250.0), (100.0, 200.0));

        // The cursor has moved ten to the right and twenty down.
        assert_eq!(drag.destination((160.0, 270.0)), (110.0, 220.0));
    }

    #[test]
    fn the_window_does_not_jump_when_the_drag_starts() {
        let window = (100.0, 200.0);
        let cursor = (150.0, 250.0);

        let drag = Drag::start(cursor, window);

        assert_eq!(drag.destination(cursor), (window.0 as f32, window.1 as f32));
    }

    #[test]
    fn a_drag_back_to_the_start_puts_the_window_back() {
        let drag = Drag::start((150.0, 250.0), (100.0, 200.0));

        assert_eq!(drag.destination((150.0, 250.0)), (100.0, 200.0));
    }
}
