//! The pictures the user can replace from the menu bar.
//!
//! Implements `.planning/phases/05-plushie-rust/05-04-PLAN.md`.
//!
//! Ports `pickImageFor` from `main.js:112-131`: the file the user chooses
//! is copied into the app's data directory before it is used, so the app
//! still has the picture after the original is moved or deleted.

use std::path::{Path, PathBuf};

use crate::domain::config::UserConfig;

/// Which of the user's pictures a menu item changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSlot {
    /// The picture shown during the twenty-minute work phase.
    SleepImage,

    /// The picture shown during the twenty-second rest phase.
    RestImage,

    /// The picture in the macOS menu bar.
    TrayIcon,

    /// The picture of the app itself.
    AppIcon,
}

impl ImageSlot {
    /// The slot a file dialog's tag refers to.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    pub fn of_tag(tag: &str) -> Option<Self> {
        match tag {
            crate::app::PICK_SLEEP_IMAGE_TAG => Some(ImageSlot::SleepImage),
            crate::app::PICK_REST_IMAGE_TAG => Some(ImageSlot::RestImage),
            crate::app::PICK_TRAY_ICON_TAG => Some(ImageSlot::TrayIcon),
            crate::app::PICK_APP_ICON_TAG => Some(ImageSlot::AppIcon),
            _ => None,
        }
    }

    /// The name the copied file gets, without its extension.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    ///
    /// The JavaScript names the copy after the settings key
    /// (`main.js:124`), so the file in the data directory is called
    /// `sleepImage.png` and the like.
    fn file_stem(&self) -> &'static str {
        match self {
            ImageSlot::SleepImage => "sleepImage",
            ImageSlot::RestImage => "restImage",
            ImageSlot::TrayIcon => "trayIcon",
            ImageSlot::AppIcon => "appIcon",
        }
    }

    /// Copy the chosen file into the app's data directory.
    ///
    /// READS: the chosen file.
    /// WRITES: the data directory.
    ///
    /// Returns where the copy is, or `None` if the copy failed -- in which
    /// case the app keeps the picture it had.
    pub fn copy_into(&self, directory: &Path, chosen: &Path) -> Option<PathBuf> {
        let extension = chosen.extension()?.to_string_lossy().to_lowercase();
        let destination = directory.join(format!("{}.{extension}", self.file_stem()));

        std::fs::copy(chosen, &destination).ok()?;
        Some(destination)
    }

    /// Put the copied file into the settings.
    ///
    /// READS: nothing.
    /// WRITES: the settings.
    pub fn put(&self, config: &mut UserConfig, path: &Path) {
        let path = path.to_string_lossy().into_owned();

        match self {
            ImageSlot::SleepImage => config.sleep_image = Some(path),
            ImageSlot::RestImage => config.rest_image = Some(path),
            ImageSlot::TrayIcon => config.tray_icon = Some(path),
            ImageSlot::AppIcon => config.app_icon = Some(path),
        }
    }
}
