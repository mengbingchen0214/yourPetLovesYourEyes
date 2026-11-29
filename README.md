# EyePet 🐾

> A desktop pet that reminds you to rest your eyes every 20 minutes.

A native **Swift + AppKit** menubar app for macOS. No Electron, no Chromium,
no embedded runtime — the whole thing is compiled straight into an `.app`
bundle.

Version: **4.0.0** (rewritten from the Rust/plushie version)

## Features

- **Tray menubar item** — countdown + menu, no Dock icon
- **Pet window** — draggable, borderless, always-on-top, position persisted
- **Rest overlay** — covers every screen during the break phase
- **20/20/20 cycle** — 20 minutes work → 20 seconds rest
- **Personalise** — custom pet image, custom tray icon, greeting text
- **Hotkey** — pause/resume with `⌘?` (configurable)
- **Donation** window with QR code
- **Ad-hoc signed** — first run: right-click → Open

## Download

GitHub Actions builds both architectures natively and publishes them as `.zip`:

| Asset | Minimum macOS | CI runner |
|---|---|---|
| `EyePet-x86_64.zip` (Intel) | **14+** | `macos-14` |
| `EyePet-arm64.zip` (Apple Silicon) | **14+** | `macos-latest` |

Head over to the
[Releases page](https://github.com/mengbingchen0214/yourPetLovesYourEyes/releases)
and grab the zip for your Mac.

## Build from source

Needs **macOS + Swift 5.9+**. The repo uses plain `swiftc` — no SwiftPM,
no Xcode project, no external build tooling.

```bash
# Auto-detect host arch + OS (local dev)
bash EyePetSwift/build.sh

# Target a specific arch (same as CI uses)
bash EyePetSwift/build.sh intel   # x86_64, macOS 14
bash EyePetSwift/build.sh arm64   # aarch64, macOS 14
```

The bundle lands at `EyePetSwift/build/EyePetSwift.app`. Double-click, or:

```bash
open EyePetSwift/build/EyePetSwift.app
```

## Layout

```
EyePetSwift/
  Sources/
    main.swift           entry point (NSApplication + AppDelegate)
    AppDelegate.swift    wires tray, pet, overlay, cycle controller
    CycleController.swift  20-20-20 state machine
    PetWindow.swift      draggable, borderless pet window
    OverlayWindow.swift  full-screen rest overlay
    DonationWindow.swift the QR-code dialog
    PetConfig.swift      config keys + Application Support path
    ImagePicker.swift    open-panel + persist custom images
    CountdownText.swift  mm:ss formatter for the tray title
    HotKey.swift         global hotkey wrapper
    Shortcut.swift       ⌘? default binding
assets/                  pet images, donation QR, icons
build/                   icon.iconset + icon.icns (shared by both builds)
.github/workflows/release.yml  the CI build + release workflow
```

## Release a new version

```bash
# 1. Bump CFBundleShortVersionString/CFBundleVersion inside
#    EyePetSwift/build.sh (the Info.plist template), commit.

# 2. Tag & push:
git tag v4.0.1
git push origin v4.0.1
```

The workflow at `.github/workflows/release.yml` takes care of the rest:
both Intel and arm64 runners build `.app`, zip them, and publish a GitHub
Release with the two assets attached.

Pushing to `main` also triggers CI as a smoke test (builds both zips but
skips the Release — no tag).

## Platform strategy

Intel Macs are pinned to macOS 14 — it is the oldest runner GitHub still
provides, and 14 is Intel's "forever OS" anyway. Apple Silicon runners
use `macos-latest` to pick up whatever Apple ships this quarter. Both
compiles target `-arch-apple-macosx14.0` so the binary will run on any
14+ Mac of that arch.

## History

| Version | Stack | Notes |
|---|---|---|
| 0.x | Electron | Original prototype |
| 1.x | Tauri | Abandoned (rust-to-frontend bridge complexity) |
| 2.x | Rust + plushie | 3 months of work; macOS 15 Sequoia NSStatusItem crash |
| 3.x | Rust + plushie + Phase 3 auto-update | Verified working on Intel macOS 15 |
| **4.x** | **Swift + AppKit** | **Current. Same binary, fewer moving parts.** |

The old Rust sources live in git history (checkout the `rust-review` or
`main` branches if you need them). They have been removed from HEAD to
keep the working tree small.

## License

See the LICENSE file in the repository.
