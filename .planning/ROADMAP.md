# Roadmap: EyePet Electron → plushie (Rust) Migration

## Overview

Rewrite the EyePet desktop app in Rust on the plushie GUI framework, in direct mode. The domain logic (state machine, timers, config) is ported GUI-free and unit-tested; the view layer is rebuilt as plushie windows; macOS gets a native `NSStatusItem` menu bar item via the `tray` crate.

Phases 1–2 are **GDLTDD**: design in doc comments and types first, `todo!()` bodies, `cargo clippy -- -D warnings` as the design-gap probe, then fill one body at a time until green.

## Phases

- [ ] **Phase 1: Domain skeleton** — GDLTDD skeleton of the domain layer; zero working lines
- [ ] **Phase 2: Domain logic** — Fill the skeleton; state machine, timers, config green and tested
- [ ] **Phase 3: plushie view layer** — Pet window, overlay windows, drag, greeting
- [ ] **Phase 4: macOS tray** — `NSStatusItem` menu bar item with countdown and menu actions
- [ ] **Phase 5: Polish & packaging** — Customization dialogs, donation, updater, CI

## Phase Details

### Phase 1: Domain skeleton
**Goal**: Every domain type, relation and function exists with docs and `todo!()` bodies, and `cargo clippy -- -D warnings` names exactly the unimplemented list.
**Depends on**: Nothing (first phase)
**Plans**: 1 plan

Plans:
- [ ] 05-01: GDLTDD skeleton — `domain/` module tree, types, signatures, `todo!()` bodies, tests written against the signatures

### Phase 2: Domain logic
**Goal**: The state machine, cycle timers, and config storage work headlessly, with tests green.
**Depends on**: Phase 1
**Plans**: 2 plans

Plans:
- [ ] 05-02: Fill the state machine and cycle timer bodies — `Greeting/Sleeping/Resting/Paused` transitions, pause/resume, progress ticks
- [ ] 05-03: Fill config persistence and the countdown formatter; domain layer fully green

### Phase 3: plushie view layer
**Goal**: A running native app: transparent frameless always-on-top pet, fullscreen overlay per monitor, drag-to-move, greeting state.
**Depends on**: Phase 2
**Plans**: 2 plans

Plans:
- [ ] 05-04: Plushie app skeleton — `App` impl, window declarations, the two windows (pet + overlay), `view` wiring to the domain
- [ ] 05-05: Wire the domain into plushie — timers as subscriptions, drag, overlay show/hide, image swap

### Phase 4: macOS tray
**Goal**: A native menu bar item showing the countdown, with the full menu: show/hide pet, pause/resume, overlay toggle, personalization, donation, quit.
**Depends on**: Phase 3
**Plans**: 1 plan

Plans:
- [ ] 05-06: `tray` crate integration — `NSStatusItem` on the main thread in direct mode, menu items dispatching domain commands, live countdown in the title

### Phase 5: Polish & packaging
**Goal**: Feature parity with the Electron app, plus a release pipeline.
**Depends on**: Phase 4
**Plans**: 2 plans

Plans:
- [ ] 05-07: Customization and donation — image picking via file dialog, greeting text editing, donation window
- [ ] 05-08: Packaging and CI — release binary, GitHub Actions workflow, README update

## Progress

| Phase | Plans Complete | Status | Completed |
|-------|----------------|--------|-----------|
| 1. Domain skeleton | 0/1 | Not started | - |
| 2. Domain logic | 0/2 | Not started | - |
| 3. plushie view layer | 0/2 | Not started | - |
| 4. macOS tray | 0/1 | Not started | - |
| 5. Polish & packaging | 0/2 | Not started | - |
