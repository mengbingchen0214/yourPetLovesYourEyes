//! The contents of the pet window.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The Electron version renders `web/index.html` into a transparent window:
//! a greeting card with the pet's picture and a start button, the pet sprite
//! with a CSS float animation while it works and a CSS nod while it rests,
//! and a dark "paused" sheet over the sprite.
//!
//! plushie has no webview, so the same screens are rebuilt as widget trees.
//! The DOM of `web/index.html` is the visual reference; the widget tree is
//! the new implementation.

use plushie::prelude::*;

use crate::app::paths::asset_path;
use crate::app::{EyePet, GREETING_START_ID, GREETING_TEXT_ID, PET_SPRITE_ID, greeting_text};
use crate::domain::cycle::PausedPhase;
use crate::domain::state::PetState;

/// The id of the greeting card's picture of the pet.
pub const GREETING_PET_ID: &str = "greeting_pet";

/// The id of the dark sheet that covers the sprite while the cycle is paused.
pub const PAUSE_SHEET_ID: &str = "pause_sheet";

/// The id of the sprite's floating wrapper.
pub const SPRITE_FLOAT_ID: &str = "sprite_float";

/// The picture the greeting card shows.
const DEFAULT_SLEEP_IMAGE: &str = "angel.png";

/// The picture shown while the pet rests.
const DEFAULT_REST_IMAGE: &str = "angel-wakeup.png";

/// The pet window's contents, for whichever phase the pet is in.
///
/// READS: the model's cycle state, settings, and speech-bubble.
/// WRITES: nothing.
///
/// The whole window is wrapped in a pointer area, so that a double-click
/// anywhere on it pops the hint. The Electron version does the same with
/// `#pet-container`, the outermost element of the page
/// (`web/index.html:208,340`).
///
/// The pet is **not** dragged from here. The Electron version listens for
/// `mousedown` on that element and moves the window by hand
/// (`web/index.html:340-355`); plushie cannot do that, and the pet window
/// has a title bar instead, which macOS drags on its own. See
/// [`crate::app::window::pet_window`].
///
/// Double-clicking anywhere on the window pops a short hint bubble above the
/// pet -- the same "右键托盘图标查看设置" hint that the Electron version
/// shows (`web/index.html:333-335,506-512`).
pub fn pet_view(model: &EyePet) -> View {
    pointer_area(PET_SPRITE_ID)
        .on_double_click(true)
        .a11y(&pet_a11y())
        .child(bubble_layer(model))
        .into()
}

/// The pet's contents layered under a double-click speech bubble.
///
/// READS: the model's speech-bubble state and cycle phase.
/// WRITES: nothing.
fn bubble_layer(model: &EyePet) -> View {
    let pet = match model.cycle.state() {
        PetState::Greeting => greeting_card(model),
        PetState::Sleeping => sprite(model, sleep_float()),
        PetState::Resting => sprite(model, rest_nod()),
        PetState::Paused => paused(model),
    };
    let bubble = model.speech_bubble.as_ref().map(|text| speech_bubble(text));

    let mut stack_builder = stack().width(Fill).height(Fill).child(pet);
    if let Some(b) = bubble {
        stack_builder = stack_builder.child(b);
    }
    stack_builder.into()
}

/// The short hint that hovers above the pet after a double-click.
///
/// READS: nothing -- the caller passes the text.
/// WRITES: nothing.
///
/// Ports `#speech-bubble` from `web/index.html:125-141`: a translucent white
/// pill centred above the pet with a soft shadow.
fn speech_bubble(hint: &str) -> View {
    floating()
        .id("speech_bubble_float")
        .translate_y(-38.0)
        .width(Fill)
        .height(Fill)
        .child(
            container()
                .id("speech_bubble")
                .align_x(Align::Center)
                .align_y(Align::Start)
                .padding(Padding::new(4.0, 10.0, 4.0, 10.0))
                .background(Color::rgba(255.0, 255.0, 255.0, 0.92))
                .border(Border::new().radius(10.0))
                .shadow(
                    Shadow::new()
                        .color(Color::rgba(0.0, 0.0, 0.0, 0.15))
                        .offset(0.0, 2.0)
                        .blur_radius(6.0),
                )
                .child(text(hint).size(12.0).color(Color::hex("#333333"))),
        )
        .into()
}

/// The greeting card: the pet's picture, what it says, and a start button.
///
/// READS: the model's greeting text.
/// WRITES: nothing.
///
/// Ports `#greeting-screen` from `web/index.html:212-216`: a translucent
/// lavender panel with the pet's picture, the greeting in a white bubble,
/// and a pink button.
fn greeting_card(model: &EyePet) -> View {
    let greeting = greeting_text(&model.config);

    container()
        .id("greeting_card")
        .align_x(Align::Center)
        .align_y(Align::Center)
        .padding(Padding::all(10.0))
        .width(Fill)
        .height(Fill)
        .background(Color::rgba(200.0, 200.0, 255.0, 0.9))
        .border(Border::new().radius(20.0))
        .child(
            column().align_x(Align::Center).spacing(8.0).children([
                View::from(
                    image(&image_source(asset_path(DEFAULT_SLEEP_IMAGE)))
                        .id(GREETING_PET_ID)
                        .width(120.0)
                        .height(120.0)
                        .content_fit(ContentFit::Contain)
                        .alt("安球"),
                ),
                View::from(
                    container()
                        .id("greeting_bubble")
                        .padding(Padding::new(6.0, 12.0, 6.0, 12.0))
                        .background(Color::rgba(255.0, 255.0, 255.0, 0.85))
                        .border(Border::new().radius(10.0))
                        .child(
                            text(greeting)
                                .id(GREETING_TEXT_ID)
                                .size(13.0)
                                .color(Color::hex("#333333")),
                        ),
                ),
                View::from(button(GREETING_START_ID, "开始护眼").style(start_button_style())),
            ]),
        )
        .into()
}

/// The pet sprite, with the animation that goes with the current phase.
///
/// READS: the model's settings.
/// WRITES: nothing.
fn sprite(model: &EyePet, animation: Animatable<f32>) -> View {
    floating()
        .id(SPRITE_FLOAT_ID)
        .translate_y(animation)
        .width(Fill)
        .height(Fill)
        .child(
            image(&current_image(model))
                .id("pet_image")
                .width(Fill)
                .height(Fill)
                .content_fit(ContentFit::Contain)
                .alt("护眼宠物")
                .opacity(0.88),
        )
        .into()
}

/// The pet sprite with the dark "paused" sheet over it.
///
/// READS: the model's settings.
/// WRITES: nothing.
///
/// The Electron version has this sheet in the markup (`web/index.html:233-235`)
/// but never puts it on screen -- `handleStateChange` removes the `visible`
/// class from every screen and the `paused` case never adds it back
/// (`web/index.html:368-416`). The sheet is restored here, because a paused
/// pet with no sign that it is paused reads as a broken app.
fn paused(model: &EyePet) -> View {
    let image_path = match model.cycle.paused_phase() {
        Some(PausedPhase::Resting) => model
            .config
            .rest_image
            .clone()
            .unwrap_or_else(|| image_source(asset_path(DEFAULT_REST_IMAGE))),
        _ => model
            .config
            .sleep_image
            .clone()
            .unwrap_or_else(|| image_source(asset_path(DEFAULT_SLEEP_IMAGE))),
    };

    stack()
        .id("paused_stack")
        .width(Fill)
        .height(Fill)
        .child(
            image(&image_path)
                .id("pet_image")
                .width(Fill)
                .height(Fill)
                .content_fit(ContentFit::Contain)
                .alt("护眼宠物"),
        )
        .child(
            container()
                .id(PAUSE_SHEET_ID)
                .align_x(Align::Center)
                .align_y(Align::Center)
                .width(Fill)
                .height(Fill)
                .background(Color::rgba(0.0, 0.0, 0.0, 0.5))
                .child(text("⏸ 已暂停").size(20.0).color(Color::white())),
        )
        .into()
}

/// The accessible name for the pet.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// The pet is a picture with no text, so a screen reader would otherwise
/// announce an unnamed region.
fn pet_a11y() -> A11y {
    A11y::new().label("护眼宠物")
}

/// The picture the pet should be showing right now.
///
/// READS: the model's settings.
/// WRITES: nothing.
///
/// The user may have replaced either picture; the bundled one is the
/// fallback. The Electron version does the same in `applyConfig`
/// (`web/index.html:272-294`).
fn current_image(model: &EyePet) -> String {
    match model.cycle.state() {
        PetState::Resting => model
            .config
            .rest_image
            .clone()
            .unwrap_or_else(|| image_source(asset_path(DEFAULT_REST_IMAGE))),
        _ => model
            .config
            .sleep_image
            .clone()
            .unwrap_or_else(|| image_source(asset_path(DEFAULT_SLEEP_IMAGE))),
    }
}

/// The gentle float the pet does while it works.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Ports `sleep-float` from `web/index.html:96-103`: eight pixels up and
/// back down again, every three seconds, easing in and out. The transition
/// runs for half that and reverses, which is the same motion.
fn sleep_float() -> Animatable<f32> {
    Transition::looping(-8.0_f32, 1_500)
        .easing(Easing::EaseInOut)
        .into()
}

/// The small nod the pet does while it rests.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Ports `rest-nod` from `web/index.html:106-113`: three pixels up and back
/// down again, every four seconds.
fn rest_nod() -> Animatable<f32> {
    Transition::looping(-3.0_f32, 2_000)
        .easing(Easing::EaseInOut)
        .into()
}

/// The start button's pink gradient.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Ports `.start-btn` from `web/index.html:59-70`: a pink gradient from
/// `#FF69B4` to `#FF1493`, white text, a rounded pill shape and a soft
/// shadow. CSS measures 135 degrees clockwise from "up", which is 45 degrees
/// in plushie's convention (0 = east, 90 = south).
fn start_button_style() -> Style {
    StyleMap::new()
        .background(Gradient::linear_from_angle(
            45.0,
            vec![(0.0, Color::hex("#FF69B4")), (1.0, Color::hex("#FF1493"))],
        ))
        .text_color(Color::white())
        .border(Border::new().radius(20.0))
        .shadow(
            Shadow::new()
                .color(Color::rgba(255.0, 105.0, 180.0, 0.4))
                .offset(0.0, 2.0)
                .blur_radius(10.0),
        )
        .into()
}

/// A path as the string the image widget wants.
///
/// READS: nothing.
/// WRITES: nothing.
fn image_source(path: std::path::PathBuf) -> String {
    path.to_string_lossy().into_owned()
}
