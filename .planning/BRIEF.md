# EyePet — Electron → plushie (Rust) Migration

**One-liner**: Rewrite the EyePet desktop pet app in Rust on the plushie GUI framework, replacing Electron's Chromium bundle with the iced-based native renderer.

> Supersedes the abandoned Tauri attempt, archived in `BRIEF.tauri-archived.md` / `ROADMAP.tauri-archived.md`.

## Problem

EyePet is a tiny desktop utility (~1600 lines of JS) that ships as a ~200MB Electron binary because it bundles an entire Chromium browser. Every release ships a browser to draw two PNG images and a countdown. The npm toolchain also fights itself: `npm install` crashes with `Cannot read properties of null (reading 'matches')` because Arborist cannot parse pnpm's symlinked virtual store.

## Why plushie

plushie is a native GUI framework whose renderer is built on iced — a Rust immediate-mode GUI library. No webview, no Chromium. The app is a normal native binary.

- **Renderer is a precompiled binary** — no Rust toolchain needed to *run* a plushie app
- **Direct mode** — in the Rust SDK the renderer embeds into the app process: one binary, no subprocess, no wire encoding
- **Multi-window** — the view declares windows; the framework manages them
- **Testing** — `TestSession` gives headless tests with no display server
- **Already proven on this machine** — `try_plushie` runs the stock renderer, 35/35 headless tests green

### The tray problem, and why direct mode solves it

plushie exposes no system-tray API. Neither does iced. macOS's `NSStatusItem` is available through the `tray` crate (which uses `objc2-app-kit` directly — its `iced` dependency is dev-only, so it does not conflict with plushie's `plushie-iced` fork).

But `NSStatusItem` must be created on the main thread, and in **direct mode the app and the renderer share one process and one main thread**. In wire mode the renderer is a separate process and the tray would have to cross the wire protocol. Direct mode is therefore the only route where the tray works naturally — which is why this migration targets the Rust SDK rather than the TypeScript SDK.

## Success Criteria

- [ ] All existing features preserved: pet window, overlay, tray, drag, customization, donation
- [ ] Native menu bar item on macOS, replacing the Electron tray
- [ ] Binary size well under 100MB (Electron is ~200MB)
- [ ] Headless tests run with no display server
- [ ] `cargo clippy -- -D warnings` clean — the same gate as `gleam build --warnings-as-errors`
- [ ] Domain logic (state machine, timers, config) has no GUI dependency and is unit-tested in isolation

## Constraints

- **Direct mode only.** Wire mode forfeits the main-thread tray and buys crash isolation we do not need.
- **GDLTDD.** Domain logic is built doc-led: `//!` module docs naming the plan item, `///` on every type/field/function, `todo!()` bodies, `cargo clippy -- -D warnings` as the design-gap probe. Fill one body, compile, repeat.
- **The Rust SDK is pre-1.0.** Pin `plushie = "=0.7.1"` exactly. `plushie::RENDERER_VERSION` warns on mismatch.
- **Do not delete the Electron implementation** until the Rust app is feature-complete. It stays the reference for behaviour and the source of the ported logic.

## Out of Scope

- No new features — pure migration
- The web landing page and the Python image-processing backend are untouched
- Windows and Linux — the tray work is macOS-specific; other platforms get the pet window and overlay, and the tray is deferred
- No code signing / notarization setup (can be added later)
