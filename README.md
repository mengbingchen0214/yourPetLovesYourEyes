# EyePet 🐾

> A desktop pet that reminds you to rest your eyes every 20 minutes.

A native **Swift + AppKit** menubar app for macOS. No Electron, no Chromium,
no embedded runtime — the whole thing is compiled straight into an `.app`
bundle.

Version: **4.1.0** (Swift + AppKit, current. Rewritten from Rust/plushie in v4.0.0)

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
| `EyePet-x86_64.zip` (Intel) | **15+** | `macos-13` (compile target 13.0, LSMinimumSystemVersion gate 15.0) |
| `EyePet-arm64.zip` (Apple Silicon) | **26+** | `macos-latest` |

Head over to the
[Releases page](https://github.com/mengbingchen0214/yourPetLovesYourEyes/releases)
and grab the zip for your Mac.

## Build from source

Needs **macOS 15+ (Intel)** or latest macOS (Apple Silicon). The repo uses plain `swiftc` — no SwiftPM,
no Xcode project, no external build tooling.

```bash
# Auto-detect host arch + SDK default (local dev on your own Mac)
bash EyePetSwift/build.sh auto

# Match CI configuration
bash EyePetSwift/build.sh intel   # x86_64, compile target 13.0, plist gate 15.0
bash EyePetSwift/build.sh arm64   # aarch64, compile target 26.0, plist gate 26.0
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

### Version number resolution

`build.sh` resolves `CFBundleShortVersionString` in this order:

| Priority | Source | Example | Notes |
|---|---|---|---|
| 1 | `EYEPET_VERSION` env var | `EYEPET_VERSION=4.1.1 bash build.sh` | Overrides everything |
| 2 | `GITHUB_REF_NAME` (CI) | tag push → `v4.1.1` stripped to `4.1.1` | CI workflow sets this |
| 3 | `git describe --tags --exact-match` | only if HEAD **is** a tag | No fallback — untagged commits get the hardcoded default |
| 4 | `CURRENT_VERSION` in build.sh | `4.1.0` | Edit this for local dev builds |

> **Why `--exact-match`?** The old `git describe --tags --always` produced
> noise like `4.0.5-15-g19aa7e51` on untagged commits, which breaks semver
> comparison in the auto-updater. Untagged commits on the main branch
> just show the hardcoded `CURRENT_VERSION` — clean and predictable.

### Step-by-step release

```bash
# 1. Bump the hardcoded default in build.sh
vim EyePetSwift/build.sh
#    CURRENT_VERSION="4.1.0"  →  CURRENT_VERSION="4.2.0"

# 2. Commit & tag
git add EyePetSwift/build.sh
git commit -m "chore(release): bump to v4.2.0"
git tag -a v4.2.0 -m "v4.2.0 — what changed"

# 3. Push. Tag triggers the full CI + Release workflow.
git push origin develop     # your dev branch
git push origin main        # optional — also triggers CI (no release gate)
git push origin v4.2.0      # this is what builds and publishes
```

The workflow at `.github/workflows/release.yml` takes care of the rest:
Intel runner (`macos-13`) compiles x86_64 against target 13.0 / plist gate 15.0;
Apple Silicon runner (`macos-latest`) compiles arm64 against target 26.0 / plist gate 26.0;
both zip and publish to the GitHub Release via `softprops/action-gh-release`.

Pushing to `main` also triggers CI as a smoke test (builds both zips but
skips the Release — gated by `startsWith(ref, 'refs/tags/')`).

## Platform strategy

GitHub's last Intel runner is `macos-13` (macOS 13 SDK). We compile
x86_64 against `-target x86_64-apple-macosx13.0` so the runner SDK is
always satisfied, but we also set `LSMinimumSystemVersion=15.0` in
Info.plist — the binary would run on macOS 13 but we intentionally
gated it because EyePet's windowing and menu bar interactions were
only verified on macOS 15+. Apple Silicon runners use `macos-latest`
(whatever macOS Apple ships that quarter) with `-target aarch64-apple-macosx26.0`
and `LSMinimumSystemVersion=26.0` in plist — target and gate match
since the runner SDK always covers both.

> **Why separate compile target and runtime gate?**
> Swift (and clang) reject a `-target` higher than the runner's SDK.
> But nothing stops us from shipping a binary compiled on macOS 13 SDK
> that refuses to launch on old OSes — the plist gate enforces that at
> launch time before any code runs.

## History

| Version | Stack | Notes |
|---|---|---|
| 0.x | Electron | Original prototype |
| 1.x | Tauri | Abandoned (rust-to-frontend bridge complexity) |
| 2.x | Rust + plushie | 3 months of work; macOS 15 Sequoia NSStatusItem crash |
| 3.x | Rust + plushie + Phase 3 auto-update | Verified working on Intel macOS 15 |
| **4.x** | **Swift + AppKit** | **Current. Same binary, fewer moving parts.** |

The old Rust sources live in the `develop` and `rust-review` branches.
They have been removed from HEAD to keep the working tree small.

## License

See the LICENSE file in the repository.
