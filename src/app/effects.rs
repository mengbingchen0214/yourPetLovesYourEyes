//! Turning the cycle's requests into things the app actually does.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The domain returns a list of [`CycleEffect`]s instead of performing the
//! side effects itself. This module is where those requests are carried
//! out: the app's own state is changed, and the commands the window system
//! needs are collected and returned.

use plushie::prelude::*;

use crate::app::EyePet;
use crate::domain::cycle::CycleEffect;

/// Apply the cycle's effects to the app, and report the commands they need.
///
/// READS: nothing.
/// WRITES: the model's view state, and the pet window's position.
///
/// The effects are applied in the order the cycle returned them, but the
/// commands they produce are batched rather than ordered -- the window
/// system does not care which order the moves arrive in.
pub fn apply(model: &mut EyePet, effects: &[CycleEffect]) -> Command {
    let mut commands = Vec::new();

    for effect in effects {
        match effect {
            CycleEffect::ShowOverlay => {
                if model.config.overlay_enabled {
                    // The pet window is left exactly where it is -- not
                    // moved, not re-layered. The overlay carries its own
                    // picture and covers the screen on its own; touching the
                    // pet during the rest phase only makes it jump.
                    model.view.overlay_visible = true;
                }
            }
            CycleEffect::HideOverlay => model.view.overlay_visible = false,
            CycleEffect::MovePetToHomeSpot => commands.push(model.move_pet_home()),
            CycleEffect::StartCountdownDisplay => model.view.countdown_visible = true,
            CycleEffect::StopCountdownDisplay => model.view.countdown_visible = false,
        }
    }

    Command::batch(commands)
}
