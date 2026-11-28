//! EyePet -- a desktop pet that reminds you to rest your eyes every 20 minutes.
//!
//! Implements `.planning/phases/05-plushie-rust/05-01-PLAN.md`.
//!
//! The crate is a library plus a thin binary. The library exists so the
//! integration tests in `tests/` can reach the domain layer; a binary-only
//! crate cannot be imported by them.
//!
//! - [`domain`] -- the pet's behaviour, with no GUI dependency
//! - [`app`] -- the plushie windows and the binding of the domain to them
//! - [`tray`] -- the macOS menu bar item
//! - [`update`] -- Phase 3 automatic update via GitHub Releases

pub mod app;
pub mod domain;
pub mod tray;
pub mod update;
