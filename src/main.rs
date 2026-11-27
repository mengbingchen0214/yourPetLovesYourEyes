//! EyePet's entry point.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The behaviour lives in the library; this binary only starts it.
//!
//! `plushie::cli::run` is the direct-mode entry: the renderer is embedded in
//! this binary and runs on this process's main thread. That matters for the
//! macOS menu bar item, which has to be created on the main thread -- in wire mode
//! the renderer would be a separate process and the main thread would be free
//! for something else, but the app and the renderer would no longer share
//! one event loop.
//!
//! The CLI entry also gives the app the `--plushie-*` debugging flags for
//! free: `--plushie-inspect` prints the widget tree and exits, and
//! `--plushie-script` runs an automation script against it.

use eyepet::app::EyePet;

fn main() -> plushie::Result {
    plushie::cli::run::<EyePet>()
}
