//! The contents of the rest overlay.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The Electron overlay is a bare grey scrim (`web/overlay.html:1-13`): a
//! `rgba(128, 128, 128, 0.55)` sheet that makes the screen unusable for the
//! twenty seconds of the rest phase. This version keeps that scrim and adds
//! the two things the screen needs to be useful: what is happening, and how
//! long is left.
//!
//! The countdown sits near the bottom of the screen, where it is readable
//! without covering whatever is behind the scrim. The pet window is not
//! moved or re-layered while the overlay is up, so nothing has to be
//! arranged around it.

use plushie::prelude::*;

use crate::app::EyePet;

/// The id of the overlay's countdown.
pub const OVERLAY_COUNTDOWN_ID: &str = "overlay_countdown";

/// The id of the overlay's message.
pub const OVERLAY_MESSAGE_ID: &str = "overlay_message";

/// The rest overlay's contents: a grey scrim, a message, and a countdown.
///
/// READS: the model's countdown text, and whether the overlay is showing.
/// WRITES: nothing.
///
/// The scrim is only there while the overlay is showing. The window itself
/// is always there -- see [`crate::app::window::overlay_window`] for why
/// the number of windows has to stay the same -- but a window that is not
/// showing has nothing to draw.
pub fn overlay_view(model: &EyePet) -> View {
    if !model.view.overlay_visible {
        return container().into();
    }

    container()
        .id("overlay_scrim")
        .align_x(Align::Center)
        .align_y(Align::End)
        .width(Fill)
        .height(Fill)
        .padding(Padding::new(0.0, 0.0, 96.0, 0.0))
        .background(Color::rgba(128.0, 128.0, 128.0, 0.55))
        .child(
            column()
                .align_x(Align::Center)
                .spacing(10.0)
                .child(
                    text("🌿  该让眼睛歇歇啦")
                        .id(OVERLAY_MESSAGE_ID)
                        .size(26.0)
                        .color(Color::white()),
                )
                .child(
                    text(&model.view.countdown_text)
                        .id(OVERLAY_COUNTDOWN_ID)
                        .size(44.0)
                        .color(Color::white()),
                ),
        )
        .into()
}
