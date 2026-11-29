//! The plushie view layer: the pet window, the rest overlay, and the wiring
//! that puts the domain's cycle in front of the user.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.

//! # What is different from the Electron version
//!
//! **The pet is a widget tree, not a web page.** The Electron version renders
//! `web/index.html` in a transparent `BrowserWindow`. plushie has no webview,
//! so the pet is an iced widget tree (`app::pet_view`) and the rest overlay
//! is another one (`app::overlay_view`).
//!
//! **One overlay, not one per display.** The Electron version creates an
//! overlay window for every display (`web/lib/overlay-manager.js:16-49`).
//! plushie exposes no way to enumerate displays -- `Command::monitor_size`
//! reports the size of the display containing ONE window, and `system_info`
//! carries no display geometry at all -- so the overlay covers the display
//! the pet is on. That is a documented difference, not an oversight.
//!
//! **One tick, not four timers.** The Electron version arms a `setTimeout`
//! per phase and runs a `setInterval` for the tray countdown
//! (`web/lib/state-machine.js:89-93`, `:133-137`). Here one
//! `Subscription::every` ticks once a second; the domain owns the deadline
//! and says when the phase is over, and the model keeps the formatted
//! countdown text that the tray will read in Phase 4.
//!
//! **The position is written on a throttle.** The Electron version writes
//! the pet's position to disk when the drag ends (`main.js:298-305`).
//! plushie reports a window move event for every step of a drag, and there
//! is no "drag ended" event, so the position is written at most every
//! [`SAVE_THROTTLE_MILLIS`] -- the last write of a drag lands within a
//! quarter second of the pet coming to rest.
//!
//! **The pet is dragged by its title bar.** The pet window is a normal
//! window, so macOS does the dragging. See [`window::pet_window`] for why
//! it is not the frameless window the Electron version used, and why there
//! is no hand-written drag here.
//!
//! **The windows' ids are learned, not assumed.** plushie wraps more than
//! one window in a synthetic container and prefixes their ids with it: the
//! pet window is `root/pet`, not `pet`. The app learns each id from the
//! window's `Opened` event and addresses the window by that. See
//! [`EyePet::window_id`].

pub mod dialog;
mod display;
mod effects;
mod images;
mod jitter;
mod overlay_view;
mod paths;
mod pet_view;
mod window;

pub use paths::{asset_path, config_path};

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use plushie::event::{EffectEvent, EffectResult, WindowEvent, WindowEventType};
use plushie::prelude::*;
use serde_json::Value;

use crate::app::dialog::{Dialog, UpdateState};
use crate::app::images::ImageSlot;
use crate::domain::clock::{Clock, SystemClock};
use crate::domain::config;
use crate::domain::config::{UserConfig, WindowPosition};
use crate::domain::countdown;
use crate::domain::cycle::Cycle;
use crate::domain::state::PetState;
use crate::tray::menu::MenuState;
use crate::tray::{self, TrayAction, TrayEvent};
use crate::update::{self, ReleaseInfo, UpdateError};

/// The id of the greeting card's start button.
pub const GREETING_START_ID: &str = "greeting_start";

/// The id of the greeting card's text.
pub const GREETING_TEXT_ID: &str = "greeting_text";

/// The id of the pointer area that wraps the pet window's contents.
pub const PET_SPRITE_ID: &str = "pet_sprite";

/// The custom event family that asks for a delayed settings write.
pub const SAVE_POSITION_FAMILY: &str = "eyepet:save_position";

/// The tag of the once-a-second tick.
pub const TICK_TAG: &str = "tick";

/// The tag of the file dialog for the twenty-minute picture.
pub const PICK_SLEEP_IMAGE_TAG: &str = "pick_sleep_image";

/// The tag of the file dialog for the twenty-second picture.
pub const PICK_REST_IMAGE_TAG: &str = "pick_rest_image";

/// The tag of the file dialog for the menu bar icon.
pub const PICK_TRAY_ICON_TAG: &str = "pick_tray_icon";

/// The greeting the pet says when the user has not written one.
///
/// The JavaScript has the same string at `main.js:197`.
pub const DEFAULT_GREETING: &str = "我是安球，阿弥陀佛。";

/// How long the delayed write waits before actually going to disk, in milliseconds.
pub const SAVE_THROTTLE_MILLIS: i64 = 250;

/// How long a double-click speech bubble stays on screen, in milliseconds.
///
/// The Electron version shows it for three seconds
/// (`web/index.html:506-512`).
pub const BUBBLE_DURATION_MILLIS: i64 = 3000;

/// The size of the display the pet is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MonitorSize {
    /// The display's width, in logical pixels.
    pub width: f32,

    /// The display's height, in logical pixels.
    pub height: f32,
}

/// The size to use when the display's own size cannot be read.
///
/// Big enough to cover any screen, so that the rest overlay covers the
/// display even on a machine where the size could not be asked for.
const FALLBACK_DISPLAY_SIZE: MonitorSize = MonitorSize {
    width: 1920.0,
    height: 1080.0,
};

/// What the windows are currently showing.
///
/// READS: nothing.
/// WRITES: nothing -- this is state, not behaviour.
#[derive(Debug, Clone)]
pub struct ViewState {
    /// Whether the rest overlay is showing.
    pub overlay_visible: bool,

    /// Whether the pet window is showing.
    ///
    /// On at the start: the pet is the whole point of the app, and the
    /// Electron version shows the window as soon as it is created
    /// (`main.js:70`). Only the menu bar's "隐藏宠物" item turns it off.
    pub pet_visible: bool,

    /// Whether a countdown is being displayed.
    pub countdown_visible: bool,

    /// The countdown, formatted `mm:ss`.
    ///
    /// `已暂停` while the cycle is paused, `--:--` when there is no
    /// countdown to show -- the same three cases the Electron tray menu
    /// distinguishes (`web/lib/tray-manager.js:30-42`).
    pub countdown_text: String,
}

/// The view state the app starts in.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// Hand-written rather than derived, because the pet window is visible from
/// the start and a derived `Default` would hide it.
impl Default for ViewState {
    fn default() -> Self {
        ViewState {
            overlay_visible: false,
            pet_visible: true,
            countdown_visible: false,
            countdown_text: PetState::Greeting.label().to_string(),
        }
    }
}

/// The application.
///
/// READS: the settings file, the system clock, the display size.
/// WRITES: the settings file.
pub struct EyePet {
    /// The domain cycle: which phase the pet is in, and when it ends.
    pub cycle: Cycle,

    /// The user's settings.
    pub config: UserConfig,

    /// What the windows are currently showing.
    pub view: ViewState,

    /// Where the time comes from.
    ///
    /// Public so a test can put a [`FixedClock`] in its place; the app
    /// itself only ever reads it.
    pub clock: Box<dyn Clock + Send>,

    /// Where the settings file lives.
    ///
    /// Public so a test can point it at a scratch directory instead of the
    /// user's real settings.
    pub settings_path: PathBuf,

    /// The size of the display the pet is on, once it has been read.
    ///
    /// Read once, when the app starts, and never changed: the rest
    /// overlay is created with it, and a window that is resized after it
    /// has been opened comes back with a title bar it never asked for.
    monitor: Option<MonitorSize>,

    /// When the settings were last written to disk.
    last_save_millis: i64,

    /// Whether a delayed settings write is already scheduled.
    save_scheduled: bool,

    /// The random source for the pet's first-run position.
    jitter: jitter::Jitter,

    /// The window the user has asked for, if any.
    pub dialog: Option<Dialog>,

    /// The ids the window system gave the app's windows.
    ///
    /// Keyed by the name the app chose (`"pet"`, `"overlay"`, ...), with
    /// the id the window system reported as the value.
    ///
    /// plushie puts more than one window in a synthetic container and
    /// prefixes their ids with it -- the pet window is `root/pet`, not
    /// `pet` -- so the id the app has to address a window by is not one
    /// it can write down. It is learned from the `Opened` event instead.
    window_ids: HashMap<String, String>,

    /// The hint the pet just said, if the user double-clicked it.
    ///
    /// Ports `showBubble` from `web/index.html:506-512`: a short text that
    /// appears above the pet for three seconds and then vanishes.
    speech_bubble: Option<String>,

    /// When the speech bubble expires, in milliseconds since the epoch.
    ///
    /// `0` while no bubble is up.
    bubble_expires_millis: i64,

    /// The one-way channel from background auto-update threads.
    ///
    /// Phase 3. `mpsc` because the background thread runs on `std::thread`
    /// and needs to deliver results back to plushie's main thread. `None`
    /// when no background work is in flight.
    update_bg_rx: Option<mpsc::Receiver<UpdateBgMessage>>,
}

/// What a background auto-update thread just finished.
#[derive(Debug, Clone)]
enum UpdateBgMessage {
    /// The initial check-for-update call returned, or failed.
    CheckDone(Result<Option<ReleaseInfo>, UpdateError>),

    /// The download + replace + relaunch finished (or failed to start).
    ///
    /// On success the old process is already gone -- this message only
    /// arrives here on failure, so the user can see an error dialog.
    DownloadDone(Result<(), UpdateError>),
}

/// The greeting the pet says.
///
/// READS: the settings.
/// WRITES: nothing.
///
/// The JavaScript reads it as `userConfig.greetingText || '我是安球，阿弥陀佛。'`
/// (`main.js:197`), so a greeting the user has emptied falls back to the
/// default. The `||` is the whole reason an empty greeting is not a
/// greeting here either.
pub fn greeting_text(config: &UserConfig) -> &str {
    match config.greeting_text.as_deref() {
        Some(text) if !text.is_empty() => text,
        _ => DEFAULT_GREETING,
    }
}

impl EyePet {
    /// The app, with everything it needs.
    ///
    /// READS: nothing.
    /// WRITES: nothing.
    pub fn new(
        cycle: Cycle,
        config: UserConfig,
        clock: Box<dyn Clock + Send>,
        settings_path: PathBuf,
    ) -> Self {
        EyePet {
            cycle,
            config,
            view: ViewState::default(),
            clock,
            settings_path,
            monitor: None,
            last_save_millis: 0,
            save_scheduled: false,
            jitter: jitter::Jitter::from_clock(),
            dialog: None,
            window_ids: HashMap::new(),
            speech_bubble: None,
            bubble_expires_millis: 0,
            update_bg_rx: None,
        }
    }

    /// The current time, in milliseconds since the epoch.
    ///
    /// READS: the clock.
    /// WRITES: nothing.
    pub fn now_millis(&self) -> i64 {
        self.clock.now_millis()
    }

    /// Begin the work phase -- what the greeting card's button does.
    ///
    /// READS: the clock.
    /// WRITES: the cycle, the view state, the pet window's position.
    pub fn start_cycle(&mut self) -> Command {
        let now = self.now_millis();
        let effects = self.cycle.start_sleeping(now);
        self.refresh_countdown(now);
        effects::apply(self, &effects)
    }

    /// Pause the cycle if it is running, or resume it if it is paused.
    ///
    /// READS: the clock.
    /// WRITES: the cycle, the view state, the pet window's position.
    ///
    /// This is what the menu bar's "暂停/继续" item does
    /// (`web/lib/tray-manager.js:160-166`).
    pub fn toggle_pause(&mut self) -> Command {
        let now = self.now_millis();
        let effects = match self.cycle.state() {
            PetState::Paused => self.cycle.resume(now),
            _ => self.cycle.pause(now),
        };
        self.refresh_countdown(now);
        effects::apply(self, &effects)
    }

    /// Advance the cycle by one tick.
    ///
    /// READS: the clock.
    /// WRITES: the cycle, the view state, the pet window's position.
    ///
    /// The tick does not decide when a phase ends -- the cycle does, by
    /// comparing the deadline with the time. This only asks.
    pub fn tick(&mut self) -> Command {
        let now = self.now_millis();
        let effects = self.cycle.tick(now);
        self.refresh_countdown(now);
        self.clear_expired_bubble(now);
        // Phase 3: poll the background auto-update channel every tick.
        self.poll_update_bg_channel();
        effects::apply(self, &effects)
    }

    /// Show the short hint the pet says when the user double-clicks it.
    ///
    /// READS: the clock.
    /// WRITES: the speech bubble and its expiry.
    ///
    /// Ports `showBubble('右键托盘图标查看设置')` from
    /// `web/index.html:333-335`.
    pub fn show_speech_bubble(&mut self) {
        let now = self.now_millis();
        self.speech_bubble = Some("右键托盘图标查看设置".to_string());
        self.bubble_expires_millis = now + BUBBLE_DURATION_MILLIS;
    }

    /// Clear the speech bubble if it has been up long enough.
    ///
    /// READS: the clock.
    /// WRITES: the speech bubble.
    fn clear_expired_bubble(&mut self, now_millis: i64) {
        if self.speech_bubble.is_some() && self.bubble_expires_millis <= now_millis {
            self.speech_bubble = None;
            self.bubble_expires_millis = 0;
        }
    }

    /// Handle a window lifecycle event.
    ///
    /// READS: the window's new position.
    /// WRITES: the settings, and the settings file.
    ///
    /// The event carries the id the window system gave the window, which
    /// is not the name the app chose -- plushie prefixes it with the
    /// container the window sits in ("root/pet"). The event is matched on
    /// the name, and the id is remembered so that the app can address
    /// the window by it later. See [`EyePet::window_id`].
    pub fn on_window_event(&mut self, event: &WindowEvent) -> Command {
        let name = window_name(&event.window_id);

        match event.event_type {
            WindowEventType::Opened => self.on_window_opened(name, &event.window_id),
            WindowEventType::Moved => self.on_window_moved(name, event),
            // The user closed the window with its close button. The
            // Electron dialogs answer that with "cancelled"
            // (`dlg.on('closed', () => resolve(null))`, `main.js:192`),
            // so the dialog goes away and nothing is changed.
            WindowEventType::CloseRequested | WindowEventType::Closed => self.close_dialog(name),
            _ => Command::none(),
        }
    }

    /// The id to address a window by.
    ///
    /// READS: the ids the window system has reported.
    /// WRITES: nothing.
    ///
    /// The name the app chose for a window is not the id the window
    /// system knows it by: plushie puts more than one window in a
    /// synthetic container and prefixes their ids with it, so the pet
    /// window is `root/pet` while the app calls it `pet`. The id is
    /// learned when the window opens, and this hands it back.
    ///
    /// Before the window has opened there is no id to hand back, so the
    /// name is used -- which is right when the app runs with a single
    /// window, because then plushie does not add a prefix.
    fn window_id(&self, name: &str) -> String {
        match self.window_ids.get(name) {
            Some(id) => id.clone(),
            None => name.to_string(),
        }
    }

    /// A dialog window was closed.
    ///
    /// READS: the name of the window that was closed.
    /// WRITES: the dialog state.
    ///
    /// Closing the window is the same as pressing the cancel button, so
    /// whatever was typed is thrown away. The renderer does not close a
    /// window on its own -- it asks first, and leaves the window open
    /// until the app takes it out of the view -- so the app has to answer.
    fn close_dialog(&mut self, name: &str) -> Command {
        let is_a_dialog = matches!(
            (&self.dialog, name),
            (Some(Dialog::Greeting { .. }), dialog::GREETING_WINDOW_ID)
                | (Some(Dialog::Donation), dialog::DONATION_WINDOW_ID)
                | (Some(Dialog::Update { .. }), dialog::UPDATE_WINDOW_ID)
        );

        if !is_a_dialog {
            return Command::none();
        }

        self.dialog = None;
        Command::none()
    }

    /// Handle the result of a query the app issued.
    ///
    /// READS: the file the user chose in a dialog.
    /// WRITES: the settings.
    pub fn on_effect_event(&mut self, event: &EffectEvent) -> Command {
        if let EffectResult::FileOpened { path } = &event.result {
            return self.on_file_chosen(&event.tag, Path::new(path));
        }

        Command::none()
    }

    /// A window has just appeared.
    ///
    /// READS: the saved position.
    /// WRITES: the pet window's position.
    ///
    /// `name` is the name the app gave the window; `window_id` is the id
    /// the window system knows it by. The two are not the same -- see
    /// [`EyePet::window_id`].
    fn on_window_opened(&mut self, name: &str, window_id: &str) -> Command {
        self.window_ids
            .insert(name.to_string(), window_id.to_string());

        match name {
            window::PET_WINDOW_ID => {
                // Put the pet where it belongs: where the user left it, or
                // somewhere random if they have never moved it. This has to
                // wait for the window to exist, because the builder's
                // `position` property is not one the renderer reads.
                self.move_pet_home()
            }
            window::OVERLAY_WINDOW_ID => {
                // The overlay covers the whole screen, so it must not swallow
                // the clicks meant for the desktop behind it. The Electron
                // overlay does the same with `setIgnoreMouseEvents`
                // (`web/lib/overlay-manager.js:43`).
                // The title bar is above the screen, so the content -- and
                // the scrim drawn in it -- starts at the top of the display.
                // See window::OVERLAY_TITLE_BAR_OFFSET.
                Command::batch([
                    Command::move_window(window_id, 0.0, -window::OVERLAY_TITLE_BAR_OFFSET),
                    Command::enable_mouse_passthrough(window_id),
                ])
            }
            dialog::GREETING_WINDOW_ID => {
                // Put the caret in the field, the way the Electron dialog
                // does with `input.focus()` (`web/input-dialog.html:48`).
                // The window has only just opened, so it is brought to the
                // front first.
                Command::batch([
                    Command::focus_window(window_id),
                    Command::focus(dialog::GREETING_INPUT_ID),
                ])
            }
            _ => Command::none(),
        }
    }

    /// The pet window has moved.
    ///
    /// READS: the window's new position.
    /// WRITES: the settings, and the settings file.
    fn on_window_moved(&mut self, name: &str, event: &WindowEvent) -> Command {
        if name != window::PET_WINDOW_ID {
            return Command::none();
        }

        let (Some(x), Some(y)) = (event.x, event.y) else {
            return Command::none();
        };

        self.config.saved_position = Some(WindowPosition {
            x: x as f64,
            y: y as f64,
        });

        let now = self.now_millis();
        if now - self.last_save_millis >= SAVE_THROTTLE_MILLIS {
            self.last_save_millis = now;
            self.write_settings();
            return Command::none();
        }

        if self.save_scheduled {
            return Command::none();
        }

        self.save_scheduled = true;
        Command::send_after(
            Duration::from_millis(SAVE_THROTTLE_MILLIS as u64),
            save_position_event(),
        )
    }

    /// Write the settings to disk.
    ///
    /// READS: the settings file's directory.
    /// WRITES: the settings file.
    fn write_settings(&mut self) {
        let path = self.settings_path.clone();
        if let Err(error) = config::save(&path, &self.config) {
            eprintln!("[EyePet] could not save the settings: {error}");
        }
    }

    /// Write the settings now, because a delayed write came due.
    ///
    /// READS: nothing.
    /// WRITES: the settings file.
    fn save_settings(&mut self) -> Command {
        self.save_scheduled = false;
        self.last_save_millis = self.now_millis();
        self.write_settings();
        Command::none()
    }

    /// Refresh the countdown text.
    ///
    /// READS: the cycle's deadline.
    /// WRITES: the view state, and the menu bar.
    fn refresh_countdown(&mut self, now: i64) {
        self.view.countdown_text = match self.cycle.remaining_millis(now) {
            Some(remaining) => countdown::format_remaining(remaining),
            None => self.cycle.state().label().to_string(),
        };

        self.refresh_tray();
    }

    /// Put the pet where it belongs: where the user left it, or somewhere
    /// random if they have never moved it.
    ///
    /// READS: the saved position, and the display size.
    /// WRITES: the pet window's position.
    fn move_pet_home(&mut self) -> Command {
        let id = self.window_id(window::PET_WINDOW_ID);

        if let Some(position) = self.config.saved_position {
            return Command::move_window(&id, position.x as f32, position.y as f32);
        }

        let (x, y) = self.destination(self.display_size());
        Command::move_window(&id, x, y)
    }

    /// The size of the display the pet is placed on.
    ///
    /// READS: the display size.
    /// WRITES: nothing.
    ///
    /// The size of the primary display, or a size big enough to cover
    /// any screen when it could not be read.
    fn display_size(&self) -> MonitorSize {
        self.monitor.unwrap_or(FALLBACK_DISPLAY_SIZE)
    }

    /// Where the pet should go on a display of the given size.
    ///
    /// READS: the random source.
    /// WRITES: the random source.
    ///
    /// The centre is the Electron formula (`web/lib/state-machine.js:38-51`):
    /// the middle of the work area, with the pet taken to be 200 by 200. The
    /// random spot is the Electron formula too
    /// (`web/lib/state-machine.js:27-36`): a hundred pixels in from the
    /// edge, anywhere in between.
    ///
    /// One difference the port cannot avoid: the JavaScript measures the
    /// display's *work area* (`display.workAreaSize`), which leaves out the
    /// dock and the menu bar. plushie reports the whole monitor, so on a
    /// Mac with a dock the pet may land a little lower than it used to.
    fn destination(&mut self, monitor: MonitorSize) -> (f32, f32) {
        const MARGIN: f32 = 100.0;

        let span_x = (monitor.width - window::PLACEMENT_WIDTH - MARGIN * 2.0).max(0.0);
        let span_y = (monitor.height - window::PLACEMENT_HEIGHT - MARGIN * 2.0).max(0.0);

        (
            MARGIN + self.jitter.below(span_x as u64) as f32,
            MARGIN + self.jitter.below(span_y as u64) as f32,
        )
    }

    /// Act on what the user did to the menu bar item.
    ///
    /// READS: the tray's event queue.
    /// WRITES: the model, and the windows.
    ///
    /// The tray's thread never changes anything itself. It says what the
    /// user wants, and the app does it here, on the app's own thread.
    pub fn handle_tray_events(&mut self) -> Command {
        let mut commands = Vec::new();

        for event in tray::drain_events() {
            match event {
                // The Electron tray shows the pet when it is clicked
                // (`web/lib/tray-manager.js:139-144`).
                TrayEvent::Clicked => self.view.pet_visible = true,
                TrayEvent::MenuRequested => {
                    if let Some(action) = self.show_tray_menu() {
                        commands.push(self.apply_tray_action(action));
                    }
                }
            }
        }

        Command::batch(commands)
    }

    /// Show the menu and find out what the user chose.
    ///
    /// READS: the model's state.
    /// WRITES: the menu bar.
    fn show_tray_menu(&self) -> Option<TrayAction> {
        let state = MenuState {
            countdown_text: self.view.countdown_text.clone(),
            overlay_enabled: self.config.overlay_enabled,
        };

        // The item is taken out of its slot while the menu is open: the menu
        // runs its own event loop, and the app's own loop can run inside it,
        // and that loop would find the slot already borrowed.
        let tray = tray::take();
        let action = tray.as_ref().and_then(|tray| tray.show_menu(&state));
        tray::put(tray);

        action
    }

    /// Do what the user asked for from the menu.
    ///
    /// READS: the clock.
    /// WRITES: the model, the windows, and the settings file.
    fn apply_tray_action(&mut self, action: TrayAction) -> Command {
        match action {
            TrayAction::ShowPet => {
                self.view.pet_visible = true;
                Command::none()
            }
            TrayAction::HidePet => {
                self.view.pet_visible = false;
                Command::none()
            }
            TrayAction::TogglePause => self.toggle_pause(),
            TrayAction::ToggleOverlay => self.toggle_overlay(),
            TrayAction::PickSleepImage => self.pick_image(PICK_SLEEP_IMAGE_TAG),
            TrayAction::PickRestImage => self.pick_image(PICK_REST_IMAGE_TAG),
            TrayAction::PickTrayIcon => self.pick_image(PICK_TRAY_ICON_TAG),
            TrayAction::EditGreeting => {
                self.open_greeting_dialog();
                Command::none()
            }
            TrayAction::ShowDonation => {
                self.open_donation_dialog();
                Command::none()
            }
            TrayAction::CheckUpdate => {
                // Phase 3: run the real update check on a background thread
                // instead of just opening the Releases page in the browser.
                self.start_update_check();
                Command::none()
            }
            TrayAction::Quit => Command::exit(),
        }
    }

    /// Open the window that changes the greeting.
    ///
    /// READS: the settings.
    /// WRITES: the model.
    ///
    /// The field starts with the greeting the pet is saying now, or the
    /// default when there is none -- the same thing the JavaScript passes
    /// to the dialog (`main.js:196`).
    pub fn open_greeting_dialog(&mut self) {
        self.dialog = Some(Dialog::Greeting {
            draft: greeting_text(&self.config).to_string(),
        });
    }

    /// Open the window that shows the donation code.
    ///
    /// READS: nothing.
    /// WRITES: the model.
    pub fn open_donation_dialog(&mut self) {
        self.dialog = Some(Dialog::Donation);
    }

    /// The text in the greeting field right now.
    ///
    /// READS: the model.
    /// WRITES: nothing.
    pub fn greeting_draft(&self) -> &str {
        match &self.dialog {
            Some(Dialog::Greeting { draft }) => draft,
            _ => "",
        }
    }

    /// The user typed in the greeting field.
    ///
    /// READS: nothing.
    /// WRITES: the model.
    ///
    /// The field is controlled, so the text has to come back into the model
    /// on every keystroke; otherwise the next frame would put the old text
    /// back in the field.
    pub fn type_greeting(&mut self, text: &str) {
        if let Some(Dialog::Greeting { draft }) = &mut self.dialog {
            *draft = text.to_string();
        }
    }

    /// Keep what the user typed and close the dialog.
    ///
    /// READS: nothing.
    /// WRITES: the settings, and the settings file.
    ///
    /// An empty greeting is stored as no greeting at all, because the
    /// JavaScript's `||` would fall back to the default anyway
    /// (`main.js:197`).
    pub fn confirm_greeting(&mut self) {
        let Some(Dialog::Greeting { draft }) = &self.dialog else {
            return;
        };

        let draft = draft.clone();
        self.config.greeting_text = if draft.is_empty() { None } else { Some(draft) };
        self.write_settings();
        self.dialog = None;
    }

    /// Close the dialog without changing anything.
    ///
    /// READS: nothing.
    /// WRITES: the model.
    pub fn cancel_dialog(&mut self) {
        self.dialog = None;
    }

    // ── Phase 3: auto-update (GitHub Releases) ──────────────────────────

    /// Start a background thread that queries GitHub for a newer release.
    ///
    /// READS: nothing.
    /// WRITES: `update_bg_rx`, the dialog.
    ///
    /// Called from the tray "🔄 检查更新" handler, or from the auto-check
    /// on launch. The thread is a plain `std::thread` -- plushie runs on
    /// the main thread and we must not block the event loop while waiting
    /// on a network request.
    ///
    /// Returns `true` if we actually started the check (no other background
    /// work is in flight).
    pub fn start_update_check(&mut self) -> bool {
        if self.update_bg_rx.is_some() {
            return false; // already checking or downloading
        }

        let version = env!("CARGO_PKG_VERSION").to_string();
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let result = update::check_for_update(&version);
            let _ = tx.send(UpdateBgMessage::CheckDone(result));
        });

        self.update_bg_rx = Some(rx);
        self.dialog = Some(Dialog::Update {
            state: UpdateState::Checking,
        });
        true
    }

    /// Poll the background auto-update channel (non-blocking) and transition
    /// the dialog state if a result arrived.
    ///
    /// READS: the bg channel.
    /// WRITES: the dialog, `update_bg_rx`.
    ///
    /// Called on every 1-second tick.
    pub fn poll_update_bg_channel(&mut self) {
        let Some(rx) = self.update_bg_rx.as_ref() else {
            return;
        };

        // Non-blocking -- if no result yet, we'll check again next tick.
        let Ok(msg) = rx.try_recv() else {
            return;
        };

        match msg {
            UpdateBgMessage::CheckDone(Ok(Some(info))) => {
                self.dialog = Some(Dialog::Update {
                    state: UpdateState::Available {
                        current: env!("CARGO_PKG_VERSION").to_string(),
                        latest: info.version,
                        body: info.body,
                        size: info.download_size,
                        download_url: info.download_url,
                    },
                });
                self.update_bg_rx = None;
                // Remember we checked, so auto-check does not fire again
                // for 24 hours -- even though this was a manual check.
                self.mark_last_update_checked();
            }
            UpdateBgMessage::CheckDone(Ok(None)) => {
                self.dialog = Some(Dialog::Update {
                    state: UpdateState::UpToDate {
                        current: env!("CARGO_PKG_VERSION").to_string(),
                    },
                });
                self.update_bg_rx = None;
                self.mark_last_update_checked();
            }
            UpdateBgMessage::CheckDone(Err(err)) => {
                self.dialog = Some(Dialog::Update {
                    state: UpdateState::Error {
                        message: err.to_string(),
                    },
                });
                self.update_bg_rx = None;
            }
            UpdateBgMessage::DownloadDone(Ok(_)) => {
                // The old process is gone if this ever arrives -- we would
                // have relaunched. So this path is effectively impossible.
            }
            UpdateBgMessage::DownloadDone(Err(err)) => {
                self.dialog = Some(Dialog::Update {
                    state: UpdateState::Error {
                        message: err.to_string(),
                    },
                });
                self.update_bg_rx = None;
            }
        }
    }

    /// User clicked "立即更新" — download + replace + relaunch on a bg thread.
    ///
    /// READS: the current dialog's `Available` state.
    /// WRITES: the dialog, `update_bg_rx`.
    ///
    /// On success the old `.app` is replaced, the new one is launched, and
    /// this process exits -- so `DownloadDone(Ok(_))` is never observed.
    pub fn start_update_download(&mut self) {
        let Some(Dialog::Update { state }) = self.dialog.clone() else {
            return;
        };
        let UpdateState::Available {
            latest,
            download_url,
            body: _,
            size: _,
            current: _,
        } = state
        else {
            return;
        };

        // Build a dummy ReleaseInfo from what we already fetched in the
        // check step. We only need download_url to perform the update.
        let release = ReleaseInfo {
            tag: format!("v{latest}"),
            version: latest,
            body: String::new(),
            download_url,
            download_size: 0, // unused by perform_update
        };

        let (tx, rx) = mpsc::channel();
        let version = release.version.clone();
        std::thread::spawn(move || {
            // perform_update returns Ok(()) only when it could not relaunch;
            // on success it replaces the app and exits this process.
            let result = update::perform_update(&release);
            let _ = tx.send(UpdateBgMessage::DownloadDone(result));
        });

        self.update_bg_rx = Some(rx);
        self.dialog = Some(Dialog::Update {
            state: UpdateState::Downloading { latest: version },
        });
    }

    /// Remember that an update check just happened, so the 24h throttle
    /// starts counting from now.
    fn mark_last_update_checked(&mut self) {
        self.config.last_update_check_unix_ms = Some(self.now_millis().max(0) as u64);
        let _ = config::save(&self.settings_path, &self.config);
    }

    /// Whether a 24-hour window has passed since the last auto-update check.
    ///
    /// READS: the config.
    /// WRITES: nothing.
    ///
    /// If there is no stored timestamp (`None`), we consider it "never
    /// checked" and return `true` so the next auto-check runs.
    fn auto_check_is_due(&self) -> bool {
        const DAY_MILLIS: u64 = 24 * 60 * 60 * 1000;

        if !self.config.auto_check_update {
            return false;
        }
        let Some(last) = self.config.last_update_check_unix_ms else {
            return true;
        };
        let now = self.now_millis().max(0) as u64;
        now.saturating_sub(last) >= DAY_MILLIS
    }

    /// Kick off the auto-check on launch if 24+ hours have passed.
    ///
    /// READS: the config.
    /// WRITES: the dialog, `update_bg_rx`.
    ///
    /// Called from `App::init()` after the EyePet is constructed.
    pub fn maybe_start_auto_check(&mut self) {
        if self.auto_check_is_due() {
            self.start_update_check();
        }
    }

    /// Turn the rest overlay on or off.
    ///
    /// READS: the clock.
    /// WRITES: the settings, the settings file, and the overlay.
    ///
    /// Ports `toggle-overlay` in `main.js:322-331`: turning it off takes the
    /// overlay down at once, and turning it on brings it back only if the
    /// pet is resting right now.
    fn toggle_overlay(&mut self) -> Command {
        self.config.overlay_enabled = !self.config.overlay_enabled;
        self.write_settings();

        if !self.config.overlay_enabled {
            self.view.overlay_visible = false;
        } else if self.cycle.state() == PetState::Resting {
            self.view.overlay_visible = true;
        }

        Command::none()
    }

    /// Ask the user for a picture.
    ///
    /// READS: nothing.
    /// WRITES: the window system.
    ///
    /// Ports `pickImageFor` in `main.js:112-131`, which opens a file dialog
    /// that only offers images.
    fn pick_image(&mut self, tag: &str) -> Command {
        let options = FileDialogOpts::new()
            .title("选择图片")
            .filter("图片", &["png", "jpg", "jpeg", "gif", "webp"]);

        Command::file_open_with(tag, options)
    }

    /// The user has chosen a picture.
    ///
    /// READS: the file the user chose.
    /// WRITES: the settings, and the settings file.
    ///
    /// The chosen file is copied into the app's data directory, so that the
    /// app still has the picture after the user moves or deletes the
    /// original (`main.js:124-126`).
    fn on_file_chosen(&mut self, tag: &str, path: &Path) -> Command {
        let Some(slot) = ImageSlot::of_tag(tag) else {
            return Command::none();
        };

        let Some(destination) = slot.copy_into(&paths::config_dir(), path) else {
            return Command::none();
        };

        slot.put(&mut self.config, &destination);
        self.write_settings();

        if slot == ImageSlot::TrayIcon {
            let _ = tray::with(|tray| tray.set_icon(&destination));
        }

        Command::none()
    }

    /// Show the countdown in the menu bar.
    ///
    /// READS: the model's countdown.
    /// WRITES: the menu bar.
    ///
    /// The Electron tray puts the countdown in the status item's title on
    /// macOS and the longer form in the tooltip
    /// (`web/lib/tray-manager.js:53-64`).
    fn refresh_tray(&self) {
        let text = &self.view.countdown_text;

        // The title is empty when there is no countdown running, as the
        // Electron tray does (`web/lib/tray-manager.js:39-48`).
        let title = if self.cycle.state().is_counting_down() {
            text.clone()
        } else {
            String::new()
        };

        let _ = tray::with(|tray| {
            tray.set_countdown(&title);
            tray.set_tooltip(&format!("护眼Pet  倒计时: {text}"));
        });
    }
}

/// The event that asks for a delayed settings write.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// A custom event rather than a command, because the app's only way to
/// learn that time has passed is to be told.
fn save_position_event() -> Event {
    Event::Widget(plushie::event::WidgetEvent {
        event_type: EventType::Custom(SAVE_POSITION_FAMILY.to_string()),
        scoped_id: ScopedId::new("eyepet", Vec::new(), None),
        value: Value::Null,
    })
}

/// The name of a window, without the container it sits in.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// plushie puts more than one window in a synthetic container and
/// prefixes their ids with it, so the pet window is `root/pet` while the
/// app calls it `pet`. The app matches windows on the last segment, so
/// that a window is found whatever container it ended up in.
fn window_name(window_id: &str) -> &str {
    window_id.rsplit('/').next().unwrap_or(window_id)
}

impl plushie::App for EyePet {
    type Model = EyePet;

    fn init() -> (Self, Command) {
        let settings_path = paths::config_path();
        let config = config::load(&settings_path);
        let mut pet = EyePet::new(
            Cycle::new(),
            config,
            Box::new(SystemClock::new()),
            settings_path,
        );
        // Phase 3: auto-check on launch (once every 24 hours). We do this
        // after construction so the model is fully wired up and can open
        // the Checking dialog if needed.
        pet.maybe_start_auto_check();

        // Read the size of the screen before anything is drawn. The rest
        // overlay is created with it, and a window that is resized after
        // it has been opened comes back with a title bar it never asked
        // for -- so the size has to be right the first time.
        if let Some((width, height)) = display::primary_display_size() {
            pet.monitor = Some(MonitorSize { width, height });
        }

        (pet, Command::none())
    }

    fn update(model: &mut Self, event: Event) -> Command {
        // The menu bar item is not part of the window system, so its events
        // arrive on their own. They are picked up here, on the app's own
        // thread, before the event is looked at.
        let tray_commands = model.handle_tray_events();

        let command = match &event {
            Event::Window(window) => model.on_window_event(window),
            Event::Effect(effect) => model.on_effect_event(effect),
            _ => match event.widget_match() {
                Some(Click(id)) if id == GREETING_START_ID => model.start_cycle(),
                Some(DoubleClick(id, _)) if id == PET_SPRITE_ID => {
                    model.show_speech_bubble();
                    Command::none()
                }
                Some(Click(id)) if id == dialog::GREETING_OK_ID => {
                    model.confirm_greeting();
                    Command::none()
                }
                Some(Click(id)) if id == dialog::GREETING_CANCEL_ID => {
                    model.cancel_dialog();
                    Command::none()
                }
                // Phase 3: update dialog buttons.
                Some(Click(id)) if id == dialog::UPDATE_INSTALL_ID => {
                    model.start_update_download();
                    Command::none()
                }
                Some(Click(id)) if id == dialog::UPDATE_CANCEL_ID || id == dialog::UPDATE_OK_ID => {
                    model.cancel_dialog();
                    Command::none()
                }
                Some(Input(id, text)) if id == dialog::GREETING_INPUT_ID => {
                    model.type_greeting(text);
                    Command::none()
                }
                Some(Submit(id, text)) if id == dialog::GREETING_INPUT_ID => {
                    // Enter in the field means "confirm", the same as the
                    // Electron dialog's keydown handler
                    // (`web/input-dialog.html:55`).
                    model.type_greeting(text);
                    model.confirm_greeting();
                    Command::none()
                }
                Some(Custom { family, .. }) if family == SAVE_POSITION_FAMILY => {
                    model.save_settings()
                }
                Some(Timer(tag)) if tag == TICK_TAG => model.tick(),
                _ => Command::none(),
            },
        };

        Command::batch([tray_commands, command])
    }

    fn view(model: &Self, _widgets: &mut WidgetRegistrar) -> ViewList {
        // The pet window and the overlay are always both here, and the
        // overlay is shown and hidden with its `visible` property.
        //
        // The reason is the window ids. plushie puts more than one window
        // in a synthetic container and prefixes their ids with it, so the
        // pet window is `root/pet` while the app has only the pet window,
        // and `pet` once there is a second one. A window whose id changes
        // is a window that is closed and opened again -- and a window that
        // is opened again lands in the middle of the screen, which is
        // exactly where the pet must not be (SPEC 2.1). Keeping the
        // number of windows the same keeps their ids the same, and the
        // pet stays where the user put it.
        let mut windows = vec![
            window::pet_window(model)
                .child(pet_view::pet_view(model))
                .into(),
            window::overlay_window(model)
                .child(overlay_view::overlay_view(model))
                .into(),
        ];

        // A window that is in the list exists; a window that is not has
        // been closed. So the dialog is opened by putting it in the list.
        match &model.dialog {
            Some(Dialog::Greeting { .. }) => {
                windows.push(dialog::greeting_window(model).into());
            }
            Some(Dialog::Donation) => {
                windows.push(dialog::donation_window().into());
            }
            Some(Dialog::Update { .. }) => {
                windows.push(dialog::update_window(model).into());
            }
            None => {}
        }

        windows.into()
    }

    fn subscribe(_model: &Self) -> Vec<Subscription> {
        vec![
            Subscription::every(Duration::from_secs(1), TICK_TAG),
            // The window events: a window opening, moving, or asking to
            // be closed. Without this subscription the renderer never
            // sends them, and the app never learns that a window has
            // opened -- so the pet is never put where it belongs, the
            // overlay is never moved onto the screen, and the size of
            // the display is never asked for.
            Subscription::on_window_event(),
        ]
    }
}
