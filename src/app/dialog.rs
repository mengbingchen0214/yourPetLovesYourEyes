//! The windows the menu bar can open on top of the pet.
//!
//! Implements `.planning/phases/05-plushie-rust/05-04-PLAN.md`.
//!
//! The Electron app opens a second `BrowserWindow` for the greeting text
//! (`main.js:164-202`) and a third for the donation code
//! (`main.js:204-281`). In plushie they are two more windows in the view,
//! opened on demand.

/// A window the user has asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    /// The window that changes the greeting the pet says.
    Greeting,

    /// The window that shows the donation code.
    Donation,
}
