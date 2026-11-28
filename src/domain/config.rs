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
#[derive(Debug, Clone, Serialize, Deserialize)]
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

    /// Whether to silently check for updates on launch (24-hour throttle).
    #[serde(default = "default_auto_check")]
    pub auto_check_update: bool,

    /// Unix timestamp of the last successful update check (millis).
    ///
    /// Used to throttle auto-checks to once every 24 hours. `None` means
    /// "never checked" -- so the next launch will check.
    #[serde(default)]
    pub last_update_check_unix_ms: Option<u64>,
}

/// The default for the overlay setting: on.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// The JavaScript default is on -- `ctx.overlayEnabled` starts as `true`
/// (`main.js:25`).
fn default_overlay_enabled() -> bool {
    true
}

/// Auto-check on by default -- Phase 3 brings this into the config so it can
/// be toggled later if the UI wants one.
fn default_auto_check() -> bool {
    true
}

/// The settings as they are when the user has changed nothing.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Hand-written rather than derived, so that it agrees with what `load`
/// produces for a missing field. A derived `Default` would give
/// `overlay_enabled` the value `false`, while serde's default gives `true`
/// -- the same setting with two different defaults depending on how the
/// config was obtained.
impl Default for UserConfig {
    fn default() -> Self {
        UserConfig {
            sleep_image: None,
            rest_image: None,
            tray_icon: None,
            app_icon: None,
            greeting_text: None,
            saved_position: None,
            overlay_enabled: default_overlay_enabled(),
            auto_check_update: default_auto_check(),
            last_update_check_unix_ms: None,
        }
    }
}

/// Read the settings from a file.
///
/// READS: the file at the given path.
/// WRITES: nothing.
///
/// A missing or malformed file yields the defaults, as the JavaScript's
/// `try`/`catch` around `JSON.parse` does (`web/lib/config.js:11-17`).
pub fn load(path: &std::path::Path) -> UserConfig {
    let Ok(contents) = std::fs::read_to_string(path) else {
        return UserConfig::default();
    };

    serde_json::from_str(&contents).unwrap_or_default()
}

/// Write the settings to a file.
///
/// READS: the settings.
/// WRITES: the file at the given path, and the directory it lives in.
///
/// Returns the error message if the write failed, so the caller can log it
/// the way the JavaScript logs it (`web/lib/config.js:19-26`).
///
/// The directory is created if it is missing. The JavaScript does not need
/// this -- Electron creates its `userData` directory before the app starts
/// -- but on a fresh machine the settings directory does not exist yet, and
/// without this the app could never remember where the user put the pet.
pub fn save(path: &std::path::Path, config: &UserConfig) -> Result<(), String> {
    let contents = serde_json::to_string_pretty(config)
        .map_err(|error| format!("[EyePet] Failed to serialise config: {error}"))?;

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("[EyePet] Failed to create the config directory: {error}"))?;
    }

    std::fs::write(path, contents)
        .map_err(|error| format!("[EyePet] Failed to save config: {error}"))
}
