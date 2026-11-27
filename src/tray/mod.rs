//! The macOS menu bar item.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! plushie has no system-tray API, and neither does iced. macOS's
//! `NSStatusItem` is available through the `tray` crate, which uses
//! `objc2-app-kit` directly. `NSStatusItem` must be created on the main
//! thread -- which direct mode provides, because the app and the renderer
//! share one process.

/// What the user chose from the menu bar item.
///
/// READS: nothing -- an intent, not a state.
/// WRITES: whatever the app layer does in response.
///
/// One variant per menu item that acts, ported from the Electron tray menu
/// in `web/lib/tray-manager.js:153-191`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    /// Bring the pet back into view.
    ShowPet,

    /// Hide the pet.
    HidePet,

    /// Pause the cycle, or resume it if it is paused.
    TogglePause,

    /// Turn the rest overlay on or off.
    ToggleOverlay,

    /// Choose a different image for the work phase.
    PickSleepImage,

    /// Choose a different image for the rest phase.
    PickRestImage,

    /// Choose a different menu bar icon.
    PickTrayIcon,

    /// Choose a different application icon.
    PickAppIcon,

    /// Edit the greeting text.
    EditGreeting,

    /// Open the donation window.
    ShowDonation,

    /// Quit the app.
    Quit,
}
