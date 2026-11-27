//! Persisted user settings.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! Ports `web/lib/config.js` and the `userConfig` object it loads.

use serde::{Deserialize, Serialize};

/// The name of the settings file inside the application data directory.
pub const CONFIG_FILENAME: &str = "config.json";

/// Where the pet was last dragged to.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// A position is stored and restored as a unit, so it is a type rather than
/// two loose numbers.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct WindowPosition {
    /// Horizontal offset from the left edge of the screen, in logical pixels.
    pub x: f64,

    /// Vertical offset from the top edge of the screen, in logical pixels.
    pub y: f64,
}

/// The user's settings.
///
/// READS: the settings file, via `load`.
/// WRITES: the settings file, via `save`.
///
/// The JavaScript keeps `savedPosition` outside `userConfig` but writes it
/// into the same JSON file (`main.js:303`), so it is one struct here.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UserConfig {
    /// Path to the image shown during the work phase.
    #[serde(default)]
    pub sleep_image: Option<String>,

    /// Path to the image shown during the rest phase.
    #[serde(default)]
    pub rest_image: Option<String>,

    /// Path to the icon shown in the menu bar.
    #[serde(default)]
    pub tray_icon: Option<String>,

    /// Path to the application icon.
    #[serde(default)]
    pub app_icon: Option<String>,

    /// The text the pet greets the user with on launch.
    #[serde(default)]
    pub greeting_text: Option<String>,

    /// Where the pet was last dragged to.
    #[serde(default)]
    pub saved_position: Option<WindowPosition>,

    /// Whether the rest overlay covers the screen.
    #[serde(default = "default_overlay_enabled")]
    pub overlay_enabled: bool,
}

/// The default for the overlay setting: on.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// The JavaScript default is on -- `ctx.overlayEnabled` starts as `true`
/// (`main.js:22`).
fn default_overlay_enabled() -> bool {
    todo!()
}

/// Read the settings from a file.
///
/// READS: the file at the given path.
/// WRITES: nothing.
///
/// A missing or malformed file yields the defaults, as the JavaScript's
/// `try`/`catch` around `JSON.parse` does (`web/lib/config.js:11-17`).
pub fn load(path: &std::path::Path) -> UserConfig {
    todo!()
}

/// Write the settings to a file.
///
/// READS: the settings.
/// WRITES: the file at the given path.
///
/// Returns the error message if the write failed, so the caller can log it
/// the way the JavaScript logs it (`web/lib/config.js:19-26`).
pub fn save(path: &std::path::Path, config: &UserConfig) -> Result<(), String> {
    todo!()
}
