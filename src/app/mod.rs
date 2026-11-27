//! The plushie app layer: windows and the binding of the domain to them.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! The Electron version renders through HTML in a `BrowserWindow`. plushie
//! has no webview -- iced draws the UI -- so the pet and the overlay are
//! rebuilt as plushie widgets. `web/index.html` and `web/overlay.html` are
//! the visual reference; the widget tree is a new implementation.

use crate::domain::{Cycle, UserConfig};

/// What the app is showing right now.
///
/// READS: the domain cycle, the user's settings.
/// WRITES: the windows and the menu bar item.
///
/// The phase the pet is in is NOT stored here: `Cycle::state()` is its one
/// home. Caching it would create a second source of truth that could
/// disagree with the first.
pub struct App {
    /// The pet's work/rest cycle.
    pub cycle: Cycle,

    /// The user's settings.
    pub config: UserConfig,
}
