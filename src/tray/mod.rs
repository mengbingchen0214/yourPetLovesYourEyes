//! The macOS menu bar item.
//!
//! Implements `.planning/phases/05-plushie-rust/05-04-PLAN.md`.
//!
//! Ports the Electron `Tray` (`web/lib/tray-manager.js`). Neither plushie nor
//! iced has a system-tray API, so this is the one part of the app that does
//! not go through the window system: the `tray` crate puts an `NSStatusItem`
//! in the macOS menu bar, and `tray-menu` builds the menu that drops down
//! from it.
//!
//! # The menu bar item must be made on the main thread
//!
//! `NSStatusItem` belongs to the main thread, and the `tray` crate says so:
//! it refuses to build one anywhere else. This is why the app runs plushie in
//! direct mode -- the app and the renderer share one process and one main
//! thread, so the item can be made before the window system starts and still
//! be the same thread that owns the event loop.
//!
//! # The tray never changes the domain
//!
//! The tray delivers an *intent* -- "the user wants to pause" -- and the app
//! applies it in its own `update`, on its own thread. The tray's thread
//! never touches the cycle.

pub mod menu;

use std::cell::RefCell;
use std::path::Path;

use image::imageops::FilterType;
use objc2_app_kit::NSEvent;
use objc2_core_graphics::{CGDisplayPixelsHigh, CGMainDisplayID};
use tray::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::tray::menu::MenuState;

/// The width the menu bar icon is drawn at, in points.
///
/// The Electron tray crops the icon to a square and resizes it to 18 pixels
/// on macOS (`web/lib/tray-manager.js:99-110`).
pub const ICON_SIZE: u32 = 18;

/// What the user asked for from the menu bar.
///
/// READS: nothing.
/// WRITES: whatever the app does in response.
///
/// One variant per line of the menu that does something. The Electron menu
/// is the source of this list (`web/lib/tray-manager.js:153-191`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    /// Show the pet window.
    ShowPet,

    /// Hide the pet window.
    HidePet,

    /// Pause the cycle, or resume it if it is paused.
    TogglePause,

    /// Turn the rest overlay on or off.
    ToggleOverlay,

    /// Choose a new picture for the twenty-minute phase.
    PickSleepImage,

    /// Choose a new picture for the twenty-second phase.
    PickRestImage,

    /// Choose a new picture for the menu bar icon.
    PickTrayIcon,

    /// Change the greeting the pet says.
    EditGreeting,

    /// Show the donation window.
    ShowDonation,

    /// Open the GitHub Releases page so the user can see if there is a newer version.
    ///
    /// Auto-download + auto-replace is Phase 3 (reqwest + zip + replace logic).
    CheckUpdate,

    /// Quit the app.
    Quit,
}

/// The menu bar item.
pub struct Tray {
    /// The status item itself.
    icon: TrayIcon,
}

thread_local! {
    /// The one menu bar item in this process.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    ///
    /// The `tray` crate's item holds a `MainThreadMarker`, so on macOS it is
    /// neither `Send` nor `Sync` -- it may only be touched on the main
    /// thread, which is exactly where the app touches it. A thread local
    /// says that in the type system instead of in a comment.
    static TRAY: RefCell<Option<Tray>> = const { RefCell::new(None) };
}

/// Put the menu bar item in place.
///
/// READS: nothing.
/// WRITES: this thread's menu bar item.
pub fn install(tray: Tray) {
    TRAY.with(|slot| *slot.borrow_mut() = Some(tray));
}

/// Take the menu bar item out of the way.
///
/// READS: nothing.
/// WRITES: this thread's menu bar item.
///
/// The item is taken out rather than borrowed while the menu is open: the
/// menu runs its own event loop, and the app's own loop can run inside it.
pub fn take() -> Option<Tray> {
    TRAY.with(|slot| slot.borrow_mut().take())
}

/// Put the menu bar item back.
///
/// READS: nothing.
/// WRITES: this thread's menu bar item.
pub fn put(tray: Option<Tray>) {
    TRAY.with(|slot| *slot.borrow_mut() = tray);
}

/// Do something with the menu bar item, if there is one.
///
/// READS: nothing.
/// WRITES: whatever the closure writes.
///
/// The item is borrowed only for the length of the call, so the closure must
/// not block.
pub fn with<R>(f: impl FnOnce(&Tray) -> R) -> Option<R> {
    TRAY.with(|slot| slot.borrow().as_ref().map(f))
}

impl Tray {
    /// A menu bar item with the given icon.
    ///
    /// READS: the icon file.
    /// WRITES: the macOS menu bar.
    ///
    /// Must be called on the main thread: `NSStatusItem` belongs to it, and
    /// the `tray` crate refuses to build one anywhere else.
    pub fn new(icon_path: &Path) -> Result<Self, String> {
        let icon = load_icon(icon_path)?;

        let icon = TrayIconBuilder::new()
            .with_id("eyepet")
            .with_icon(icon)
            .with_tooltip("护眼Pet")
            .with_title("")
            .build()
            .map_err(|error| format!("[EyePet] could not make the menu bar item: {error}"))?;

        Ok(Tray { icon })
    }

    /// Show the countdown next to the icon.
    ///
    /// READS: nothing.
    /// WRITES: the menu bar.
    ///
    /// The Electron tray puts the countdown in the status item's title on
    /// macOS (`web/lib/tray-manager.js:61-63`), so it shows in the menu bar
    /// itself rather than only in the menu.
    pub fn set_countdown(&self, text: &str) {
        self.icon.set_title(Some(text));
    }

    /// Show the full countdown when the mouse rests on the icon.
    ///
    /// READS: nothing.
    /// WRITES: the menu bar.
    ///
    /// The Electron tooltip is `护眼Pet  倒计时: mm:ss`
    /// (`web/lib/tray-manager.js:57`).
    pub fn set_tooltip(&self, text: &str) {
        let _ = self.icon.set_tooltip(Some(text));
    }

    /// Use a different picture for the menu bar icon.
    ///
    /// READS: the icon file.
    /// WRITES: the menu bar.
    pub fn set_icon(&self, path: &Path) -> Result<(), String> {
        let icon = load_icon(path)?;
        self.icon
            .set_icon(Some(icon))
            .map_err(|error| format!("[EyePet] could not change the menu bar icon: {error}"))
    }

    /// Show the menu and wait for the user to choose something.
    ///
    /// READS: the current state, and the mouse position.
    /// WRITES: the menu bar.
    ///
    /// Returns the action the user chose, or `None` if they dismissed the
    /// menu without choosing.
    ///
    /// This blocks while the menu is open -- a menu on macOS is a modal
    /// session, and it has to be on the main thread. The app's own event
    /// loop waits while it is up, so the countdown in the menu bar stands
    /// still until the menu closes. The phase itself is not affected: the
    /// cycle compares its deadline with the clock, so a phase that ended
    /// while the menu was open ends as soon as the menu closes.
    pub fn show_menu(&self, state: &MenuState) -> Option<TrayAction> {
        let menu = menu::render(&menu::describe(state));
        let chosen = menu.popup(popup_position())?;
        menu::action_of(&chosen.0)
    }
}

/// What the user did to the menu bar item.
///
/// READS: nothing.
/// WRITES: nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// The item was clicked with the left button.
    ///
    /// The Electron tray shows the pet when it is clicked
    /// (`web/lib/tray-manager.js:139-144`).
    Clicked,

    /// The item was clicked with the right button: the menu is wanted.
    MenuRequested,
}

/// Take the events the menu bar item has produced since the last time.
///
/// READS: the tray's event queue.
/// WRITES: the event queue.
///
/// The queue is shared by every tray icon in the process, which is why this
/// is a free function rather than a method.
pub fn drain_events() -> Vec<TrayEvent> {
    let mut events = Vec::new();

    while let Ok(event) = TrayIconEvent::receiver().try_recv() {
        if let TrayIconEvent::Click {
            button,
            button_state,
            ..
        } = event
        {
            // The macOS backend sends one event for the press and another for
            // the release. Only the release is a click.
            if button_state != MouseButtonState::Up {
                continue;
            }

            match button {
                MouseButton::Left => events.push(TrayEvent::Clicked),
                MouseButton::Right => events.push(TrayEvent::MenuRequested),
                _ => {}
            }
        }
    }

    events
}

/// Where the menu should open.
///
/// READS: the mouse position, and the height of the screen.
/// WRITES: nothing.
///
/// # The three coordinate systems this has to get right
///
/// The menu's position passes through three systems before it reaches
/// the screen, and each one has to be undone by the one before it:
///
/// 1. **AppKit** puts the menu's top-left corner at the point it is
///    given, in the screen's own coordinates -- the origin is at the
///    bottom left. Measured: asking for `(923.4, 314.5)` put the menu's
///    left edge at 923 and its top edge at 319.
/// 2. **`tray-menu`** flips the y it is given with
///    `CGDisplayPixelsHigh(CGMainDisplayID()) - y`, turning a top-left
///    origin into a bottom-left one.
/// 3. **`NSEvent`** reports the mouse with its origin at the bottom left.
///
/// So the value handed to `tray-menu` has to be the mouse in **top-left
/// origin, logical points** -- one flip turns it into what AppKit wants.
///
/// # Why the tray crate's own position cannot be used
///
/// The `tray` crate reports the click in **physical** pixels
/// (`to_physical(scale_factor)`), while `tray-menu` flips with the
/// screen's **logical** height. On a Retina screen the two do not
/// cancel out: the x comes out twice as large as it should be, and the
/// menu opens off the side of the screen. The position is measured here
/// instead, with the same `CGDisplayPixelsHigh` that `tray-menu` uses,
/// so the two flips line up exactly.
fn popup_position() -> tray::dpi::PhysicalPosition<f64> {
    let mouse = NSEvent::mouseLocation();
    let screen_height = CGDisplayPixelsHigh(CGMainDisplayID()) as f64;

    tray::dpi::PhysicalPosition::new(mouse.x, screen_height - mouse.y)
}

/// An icon, cropped to a square and shrunk to the menu bar's size.
///
/// READS: the icon file.
/// WRITES: nothing.
///
/// Ports the Electron tray's icon handling (`web/lib/tray-manager.js:99-110`):
/// the image is cropped to a square from the middle and resized to 18 by 18.
fn load_icon(path: &Path) -> Result<Icon, String> {
    let picture = image::open(path)
        .map_err(|error| format!("[EyePet] could not read the icon {path:?}: {error}"))?;

    let square = picture.width().min(picture.height());
    let crop_x = (picture.width() - square) / 2;
    let crop_y = (picture.height() - square) / 2;

    let cropped = picture.crop_imm(crop_x, crop_y, square, square);
    let small = cropped.resize_exact(ICON_SIZE, ICON_SIZE, FilterType::Lanczos3);
    let rgba = small.to_rgba8();

    Icon::from_rgba(rgba.into_raw(), ICON_SIZE, ICON_SIZE)
        .map_err(|error| format!("[EyePet] could not build the icon {path:?}: {error}"))
}
