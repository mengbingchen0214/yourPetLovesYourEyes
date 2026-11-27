//! EyePet's entry point.
//!
//! Implements `.planning/phases/05-plushie-rust/05-04-PLAN.md`.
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
use eyepet::tray;

fn main() -> plushie::Result {
    // The menu bar item is made here, on the main thread, before the window
    // system starts. `NSStatusItem` belongs to the main thread and the
    // `tray` crate refuses to build one anywhere else.
    match make_tray() {
        Ok(tray) => tray::install(tray),
        Err(error) => eprintln!("{error}"),
    }

    plushie::cli::run::<EyePet>()
}

/// The menu bar item, with the user's own icon if they have chosen one.
///
/// READS: the settings, and the icon file.
/// WRITES: the macOS menu bar.
fn make_tray() -> Result<tray::Tray, String> {
    let settings_path = eyepet::app::config_path();
    let settings = eyepet::domain::config::load(&settings_path);

    let icon_path = settings
        .tray_icon
        .map(std::path::PathBuf::from)
        .filter(|path| path.exists())
        .unwrap_or_else(|| eyepet::app::asset_path("icon.png"));

    tray::Tray::new(&icon_path)
}
