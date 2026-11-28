//! Where the app's files live: the settings file and the bundled images.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! The Electron version asked Electron where its data directory was
//! (`app.getPath('userData')`, `web/lib/config.js:8-10`) and read its images
//! out of an `assets` directory next to the entry script (`main.js:349-350`).
//! This module does the same two things without Electron: the data directory
//! follows the platform's own convention, and the images are looked up
//! relative to the executable or the working directory.

use std::env;
use std::path::PathBuf;

use crate::domain::config::CONFIG_FILENAME;

/// The application's name, as it appears in the data directory.
///
/// The Electron version calls `app.setName('EyePet')` (`main.js:367`), which
/// is what makes Electron's `userData` directory `.../EyePet`.
pub const APP_NAME: &str = "EyePet";

/// The directory the settings file lives in.
///
/// READS: the environment.
/// WRITES: nothing.
pub fn config_dir() -> PathBuf {
    if cfg!(target_os = "macos") {
        match env::var_os("HOME").map(PathBuf::from) {
            Some(home) => home
                .join("Library")
                .join("Application Support")
                .join(APP_NAME),
            None => PathBuf::from(APP_NAME),
        }
    } else if cfg!(target_os = "windows") {
        match env::var_os("APPDATA").map(PathBuf::from) {
            Some(app_data) => app_data.join(APP_NAME),
            None => PathBuf::from(APP_NAME),
        }
    } else {
        let base = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join(APP_NAME)
    }
}

/// The full path of the settings file.
///
/// READS: nothing.
/// WRITES: nothing.
pub fn config_path() -> PathBuf {
    config_dir().join(CONFIG_FILENAME)
}

/// The full path of one of the bundled images.
///
/// READS: the filesystem.
/// WRITES: nothing.
///
/// The search order is: the `EYEPET_ASSETS` environment variable, the
/// `Resources/assets` directory of a macOS app bundle, an `assets` directory
/// next to the executable, and finally the `web/assets` directory of the
/// source tree. The first candidate that exists wins. If none exists, the
/// last candidate is returned anyway -- a path that does not exist is a
/// clearer error than an empty one.
pub fn asset_path(name: &str) -> PathBuf {
    let dirs = asset_dirs();
    for dir in &dirs {
        let candidate = dir.join(name);
        if candidate.exists() {
            return candidate;
        }
    }
    dirs.last()
        .map(|dir| dir.join(name))
        .unwrap_or_else(|| PathBuf::from(name))
}

/// The directories the bundled images may live in, most specific first.
///
/// READS: the environment and the filesystem.
/// WRITES: nothing.
fn asset_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();

    if let Some(dir) = env::var_os("EYEPET_ASSETS") {
        dirs.push(PathBuf::from(dir));
    }

    if let Ok(executable) = env::current_exe() {
        // macOS .app bundle: `Contents/MacOS/eyepet` → `Contents/Resources/assets`
        if let Some(parent) = executable.parent() {
            dirs.push(parent.join("assets")); // bare binary: ./assets/
            if let Some(grandparent) = parent.parent() {
                dirs.push(grandparent.join("Resources").join("assets")); // .app bundle
            }
        }
    }

    dirs.push(PathBuf::from("assets"));   // project root
    dirs.push(PathBuf::from("web").join("assets")); // fallback (old Electron layout, to be removed)
    dirs
}
