# EyePet 🐾

> A desktop pet that reminds you to rest your eyes every 20 minutes.

Rewritten in Rust with [plushie](https://plushie-ui.dev), replacing the old Electron version. plushie is a native GUI framework built on iced: **no embedded Chromium**, the whole app is one binary.

## Documentation

- [docs/SPEC.md](docs/SPEC.md) — product spec: what the pet does, the 20/20/20 cycle, personalisation, auto-update, and the roadmap.
- [docs/RUST_MIGRATION_AUDIT.md](docs/RUST_MIGRATION_AUDIT.md) — the Electron-to-Rust migration audit: what was ported, what was intentionally dropped, and why.
- [docs/rust-document-led-tdd.SKILL.md](docs/rust-document-led-tdd.SKILL.md) — the document-led TDD skill used to build this Rust version.
- The sections below — implementation notes that belong next to the code.

---

## Build and run

Needs Rust 1.95+ (edition 2024) and **macOS**. Windows and Linux are not supported yet — `src/tray/mod.rs` and `src/app/display.rs` call macOS-specific `objc2` APIs directly, and these have not been wrapped in `#[cfg(target_os)]` guards. The `tray` crate used for the menu bar item is cross-platform, so porting is mainly a matter of adding those guards and replacing the two `objc2` calls with `tray`-crate equivalents. Community PRs welcome. Install Rust (which includes `cargo`) via [rustup](https://rustup.rs):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustup toolchain install 1.95   # or just `rustup update` to get the latest stable
```

Then:

```bash
cargo run                 # run it
cargo test                # run the tests (no display needed)
cargo build --release     # the binary lands in target/release/eyepet
```

The first build pulls in plushie and its renderer, which takes a while.

The app has **no Dock icon** — it leaves one item in the menu bar:

| Action | Result |
| --- | --- |
| Left-click the menu bar item | Show the pet |
| Right-click the menu bar item | Open the menu |
| Press and drag the pet | Move it (the position is remembered) |
| Click "开始护眼" on the pet | Start the 20-minute work phase |

The menu also has: pause/resume, the rest overlay, the countdown, replacing the pet pictures and the icons, editing the greeting, the donation window, and quit.

---

## Layout

```
src/
  main.rs              entry point: make the menu bar item, then hand over to plushie
  domain/              pure logic, no GUI
    cycle.rs           the 20-minute / 20-second state machine and its effects
    config.rs          reading and writing the settings
    clock.rs           an injectable clock (tests use a fixed one)
  app/                 turns the domain's effects into windows and commands
    mod.rs             the model, the event handling, the view
    pet_view.rs        the pet window's contents
    overlay_view.rs    the rest overlay
    dialog.rs          the greeting dialog, the donation dialog and the update dialog
    window.rs          making the windows
    display.rs         reading the primary display's size (macOS)
    paths.rs           where the assets and the settings live
  tray/                the macOS menu bar item (outside the window system)
backend/               the old Python backend, kept but unused
```

---

## The hard parts of using plushie

Written down because none of these can be solved by reading the documentation.

### 1. There is no system tray in plushie or iced

The menu bar item is built with the `tray` crate (`NSStatusItem`). An `NSStatusItem` belongs to the main thread, so the app has to run plushie in **direct mode** (the renderer in the same process, on the same thread) — otherwise the item cannot be made on the main thread while the renderer owns the event loop.

#### macOS 15 Sequoia fix

On macOS 15, `NSStatusItem` lazily registers a CGS/SkyLight connection listener that `CGSConnectionByID` on an uninitialized CoreGraphics connection → `SIGABRT`. The fix is to bootstrap `NSApplication.sharedApplication()` **before** constructing the tray item. The current `main.rs` does this:

```rust
let mtm = unsafe { MainThreadMarker::new_unchecked() };
let _ = NSApplication::sharedApplication(mtm);
```

Bootstrapping AppKit up front is now part of the contract — the tray is *made after* the window system's foundation is laid, not before. `plushie::cli::run` will call it again inside its own bootstrap; that is fine, `NSApplication` is a singleton.

### 2. The menu's position: three coordinate systems

The menu has to open where the cursor is, and three coordinate systems sit in the way:

- **AppKit** treats `at:` as the menu's **top-left corner**, in screen coordinates with the origin at the bottom left;
- **`tray-menu`** flips the y it is given: `CGDisplayPixelsHigh - y`;
- **`NSEvent`** reports the mouse with the origin at the **bottom left**.

The `tray` crate reports the click in **physical pixels** (×2 on Retina) while `tray-menu` flips with the **logical** height, so the two do not cancel out — the menu ends up off the side of the screen.

The fix is to measure the position here with `NSEvent::mouseLocation()`, convert it to a **top-left origin**, and hand that to `tray-menu`, so its single flip produces exactly what AppKit wants. The flip uses the very same `CGDisplayPixelsHigh` that `tray-menu` uses, so the two agree.

The menu cannot be screenshotted without screen-recording permission, so this was **measured**: a Swift probe calls AppKit directly and `CGWindowListCopyWindowInfo` measures the menu window. Asking for (923.4, 314.5) puts the menu's left edge at 923 and its top edge at 319.

### 3. Dragging the pet: let macOS do it

`Command::drag_window` cannot be used on macOS. The native drag is
`NSWindow.performWindowDragWithEvent(currentEvent)`, and `currentEvent` is only
set while a mouse event is being dispatched. iced runs **every window action
after** the event that caused it has finished (`iced_winit`'s own comment:
*"Defer all window actions to avoid compositor race conditions"*). By then
`currentEvent` is `nil`, winit's `drag_window` returns `Err(Ignored)`, and
**nothing on screen says it happened**.

A hand-written drag was tried: remember the cursor's offset on press, then
follow it on a 16ms tick. It needed `NSEvent.mouseLocation` in the window
system's coordinates, which counts from the opposite end of the screen and in
a different unit; one build left the pet 800px away from the cursor. It was
removed.

**The pet is a normal window now, with a title bar.** macOS drags it, keeps
it on the right screen, and puts the cursor back where it was. The content is
still transparent, so the pet floats over the desktop rather than sitting in
an opaque box. `closeable(false)` and `minimizable(false)` remove the red and
yellow buttons, and `resizable(false)` greys out the green one, so there is no
button to close the pet by accident.

Window `Opened`/`Moved` events have to be subscribed to explicitly
(`Subscription::on_window_event()`). Without that subscription the app never
learns the window's real id or position, so the pet opens in the middle of
the screen and its position is never saved.

### 3a. The overlay stays in the tree, so the pet never moves

plushie prefixes window ids with a synthetic container once there are two or
more windows: with only the pet the id is `pet`, with the overlay as well it
is `root/pet`. A window whose id changes is closed and opened again, and a new
window opens in the middle of the screen — that was why the pet jumped to the
centre when the rest phase started (SPEC 2.1 says it must not).

The overlay window is therefore created at launch and kept in the view list
for the whole life of the app. Its properties never change — not even
`visible`. The ids stay the same, and the pet is never rebuilt or moved while
the screen is covered. What changes is the window's **content**: an empty
container while the pet is working, and the scrim during the rest phase.

This also keeps the overlay borderless. plushie's renderer forgets a window's
decoration state on open, and the first change to any window property makes
it send all properties in an update; it then sees `decorations: false`
disagree with its remembered `true` and toggles a title bar on. With no
property changes there is no update and no title bar. Measured: the overlay
stays **1280×800 at (0,0), layer 3, no title bar** throughout.

### 4. The window's size and position properties are not what they look like

- The renderer reads `width` and `height`; it does **not** read `size`. Setting only `size` leaves the pet in an 800×600 window.
- `position` takes either the string `"centered"` or an object with `x` and `y`; an **array is ignored** and the window opens in the middle of the screen. The pet is therefore put where it belongs with `Command::move_window`, after the window has opened.

### 5. Windows have no parent-and-child relationship

The Electron version builds its dialogs with `parent: win`, so they float above the pet. plushie has no such thing — only `Normal`, `AlwaysOnTop` and `AlwaysOnBottom`.

So: **while a dialog is open the pet drops to the ordinary level**, and the dialog stays at `AlwaysOnTop`. Otherwise the pet — always on top, 200 by 260, and in the middle of the screen — covers the dialog completely. That is exactly how the donation dialog's QR code ended up invisible.

### 6. A dialog is open when it is in the view list

The renderer closes every window that is not in the view list. So "open the dialog" means putting it in the list and "close it" means taking it out; there is no separate visible/hidden state to keep in step.

### 7. The text field is a controlled component

The editor buffer of a `text_input` is re-seeded from the `value` property every time the widget is rebuilt. The model therefore has to own the draft text and write it back on every keystroke, or the next frame puts the old text back.

### 8. "Fullscreen" on macOS quietly drops the window to the ordinary level

plushie has no fullscreen window of its own. `fullscreen(true)` on a window
becomes winit's `Fullscreen::Borderless(None)`, and winit's macOS backend
answers that with `NSWindow.toggleFullScreen(nil)` — after **resetting the
window's level to normal**, because "the window level must be restored from
`CGShieldingWindowLevel()+1` back to normal in order for `toggleFullScreen` to do
anything". A menu-bar app that is not frontmost cannot enter a full-screen Space
at all, so the transition fails **silently**.

Measured on the rest overlay: with `fullscreen(true)` the window came up at the
size of the display but at **layer 0 (ordinary)** — behind every other app's
window, and under the always-on-top pet. The screen was never covered.

So the overlay does **not** ask for fullscreen. It is sized to the display
(`width`/`height`), moved to the display's top-left corner with
`Command::move_window`, and keeps `AlwaysOnTop`. Measured after the change:
the overlay is **layer 3 (always on top), 1280×800 at (0,0)**.

The size is read from `CGDisplayBounds(CGMainDisplayID())` in `init()`, before
the first view is built. The renderer only applies `width`/`height` when a
window opens or when a prop changes; resizing an opened borderless window
gives it a title bar it never asked for, so the overlay must be created at the
right size the first time.

### 9. Auto-update is wired end to end

The tray item checks GitHub Releases on launch (once every 24 hours) and on
demand; the update dialog shows the version and size, downloads the matching
`.app` zip to `~/Library/Caches/EyePet/`, extracts it, opens the new app and
re-launches. Both architectures are built natively in CI and attached to the
release as `EyePet-macos-x86_64.zip` and `EyePet-arm64.zip`. See
[docs/SPEC.md](docs/SPEC.md) §2.6 and §4.2.

---

## Honest differences from the Electron version

| | |
| --- | --- |
| Menu bar, not Dock | There is a menu bar item, but no Dock icon. |
| `Cmd+Shift+E` | **Not ported.** plushie has no global hotkey API yet. |
| The rest overlay | Covers the **primary display only**. plushie cannot enumerate displays (`monitor_size` reports the size of the one display a window is on). On a single-display machine this matches the original. |
| The pet's first position | The original measured the display's *work area* (without the Dock and the menu bar); here the whole display is used, so the pet lands a little lower. |
| While resting | The overlay covers the primary display only; other displays are not covered. |
| macOS 15 bootstrap order | The tray icon is now created *after* `NSApplication` is bootstrapped, not before. Required for Sequoia compatibility. |

---

## A temporary decision awaiting review

> **`tray::TrayIcon` is not actually `Send` on macOS.**
> The `tray` crate's documentation says it is thread safe, but its macOS implementation holds a `MainThreadMarker`, so it is neither `Send` nor `Sync`.
>
> **What it does now**: the menu bar item is kept in a `thread_local!` `RefCell<Option<Tray>>`, with `install` / `take` / `put` / `with` to reach it. The type system then says "only the main thread may touch this" rather than leaving it in a comment.
>
> **Why that is acceptable**: everything this app does is already on the main thread — that is exactly why plushie's direct mode was chosen. The item is `take()`n out while the menu is open and `put()` back afterwards, because the menu is modal and runs an event loop of its own.
>
> **What needs reviewing**: this puts "main thread only" into the types rather than into a convention. If the app ever grows a background thread — moving the file dialog off the main thread, say — this has to be looked at again.

---

## Releasing a new version

GitHub builds and publishes the Release for you. The workflow is
[`.github/workflows/release.yml`](.github/workflows/release.yml).

### One-time setup (already done in this repository)

1. The workflow file exists and declares `permissions: contents: write`. The
   default `GITHUB_TOKEN` is read-only; without that line the release job
   cannot publish or upload assets.
2. It runs on pushes to `main`, `develop` and `rust-review`, and on any tag
   matching `v*`. The two build jobs use native runners — `macos-15` for
   Intel and `macos-latest` for Apple Silicon — so no cross-compilation is
   involved.
3. Each build job assembles `dist/EyePet.app` from `build/Info.plist`, the
   compiled binary, `assets/`, and `build/icon.icns`, signs it ad-hoc with
   `codesign --sign -`, and zips it as `EyePet-x86_64.zip` or
   `EyePet-arm64.zip`.
4. The `release` job waits for both builds and runs **only on tag pushes**
   (`if: startsWith(github.ref, 'refs/tags/')`). It downloads both zips and
   attaches them to a Release via `softprops/action-gh-release@v2`.

The asset names are part of the update contract:
`src/update.rs` picks the zip with `ends_with("x86_64.zip")` or
`ends_with("arm64.zip")` at compile time. Renaming either zip breaks
auto-update for that architecture even though the Release still looks fine.

### Every release

1. Bump `version` in `Cargo.toml`, and commit it. `Cargo.lock` updates on the
   next build; commit that too. The app reads `env!("CARGO_PKG_VERSION")`, so
   this number is what the update check compares against the release tag.
2. Make sure the changes you want to ship are pushed. The workflow checks out
   the tagged commit, **not** the tip of `develop`.
3. Tag and push the tag:

   ```bash
   git tag -a v3.1.0 -m "EyePet v3.1.0 — short description"
   git push origin v3.1.0
   ```

   Use the same number as `Cargo.toml`, with a leading `v`. A tag for an
   older version is ignored by the update check: it parses both strings as
   semver and requires the release to be strictly newer.
4. Watch the run in the Actions tab. Two build jobs run in parallel, then the
   release job publishes the Release with both zips attached. A push to a
   branch builds both zips but does **not** publish a Release.

### How that connects to auto-update

On launch (once every 24 hours) and when the user picks "检查更新", the app
asks `https://api.github.com/repos/mengbingchen0214/yourPetLovesYourEyes/releases/latest`
for the newest non-draft, non-prerelease Release. It compares the tag with
`CARGO_PKG_VERSION`, and if the tag is newer, offers the matching zip. After
confirmation it downloads the zip to `~/Library/Caches/EyePet/`, unzips it,
swaps the `.app` into place (keeping the old one briefly as a backup), and
runs `open` on the new bundle before exiting the old process.

Two consequences worth knowing:

- A Release must be **published, not a draft or prerelease**, or the `latest`
  endpoint will not return it.
- The user's machine must be able to reach `api.github.com` and
  `github.com`; there is no mirror or offline path.

See [docs/SPEC.md](docs/SPEC.md) §2.6 and §4.2 for the product side.

## Platform strategy

| Architecture | macOS versions | CI runner |
|---|---|---|
| x86_64 (Intel) | **15+** (Sequoia and newer) | `macos-15` |
| arm64 (Apple Silicon) | **latest** (whatever Apple ships) | `macos-latest` |

Why the split: Intel Macs stay on macOS 15 for the foreseeable future (Sequoia is their last major release), while Apple Silicon gets every new OS as it lands. The two `.app` bundles are built natively on their own runners — no cross-compilation.

---

## Licence

See the LICENSE file in the repository.
