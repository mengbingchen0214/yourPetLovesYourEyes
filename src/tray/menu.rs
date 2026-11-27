//! The menu that drops down from the menu bar item.
//!
//! Implements `.planning/phases/05-plushie-rust/05-04-PLAN.md`.
//!
//! Ports `buildMenu` from `web/lib/tray-manager.js:153-191`.
//!
//! # Described first, rendered second
//!
//! The menu is described as plain data -- a label, an id, whether it can be
//! clicked -- and the description is then turned into `tray-menu` objects.
//! The description is what the tests look at; the `tray-menu` objects need a
//! real menu bar and cannot be built headlessly. The split keeps the part
//! that can be tested testable.
//!
//! The Electron version rebuilds the whole menu whenever the state changes
//! (`updateTrayMenu`), which is how the countdown line stays current. Only
//! two things in the menu change: the countdown line and the overlay label.

use tray_menu::{EntryKind, PopupMenu, SubMenu, TextEntry};

use crate::tray::TrayAction;

/// What the menu shows right now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuState {
    /// The countdown line, e.g. `倒计时: 19:32`.
    ///
    /// The three cases the Electron tray distinguishes
    /// (`web/lib/tray-manager.js:30-42`): a running countdown, `已暂停`, and
    /// `--:--` when there is no countdown at all.
    pub countdown_text: String,

    /// Whether the rest overlay is switched on.
    pub overlay_enabled: bool,
}

/// One line of the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuItem {
    /// A line with a label, which may or may not be clickable.
    Text {
        /// The id that comes back when the line is clicked.
        id: &'static str,

        /// The text on the line.
        label: String,

        /// Whether the line can be clicked.
        enabled: bool,
    },

    /// A separator line.
    Divider,

    /// A line with a menu of its own.
    SubMenu {
        /// The text on the line.
        label: String,

        /// The lines of the submenu.
        items: Vec<MenuItem>,
    },
}

/// The id of the "show the pet" line.
pub const SHOW_PET: &str = "show_pet";

/// The id of the "hide the pet" line.
pub const HIDE_PET: &str = "hide_pet";

/// The id of the countdown line.
pub const COUNTDOWN: &str = "countdown";

/// The id of the "pause or resume" line.
pub const TOGGLE_PAUSE: &str = "toggle_pause";

/// The id of the "screen overlay" line.
pub const TOGGLE_OVERLAY: &str = "toggle_overlay";

/// The id of the "change the twenty-minute picture" line.
pub const PICK_SLEEP_IMAGE: &str = "pick_sleep_image";

/// The id of the "change the twenty-second picture" line.
pub const PICK_REST_IMAGE: &str = "pick_rest_image";

/// The id of the "change the menu bar icon" line.
pub const PICK_TRAY_ICON: &str = "pick_tray_icon";

/// The id of the "change the app icon" line.
pub const PICK_APP_ICON: &str = "pick_app_icon";

/// The id of the "change the greeting" line.
pub const EDIT_GREETING: &str = "edit_greeting";

/// The id of the "support the developer" line.
pub const DONATION: &str = "donation";

/// The id of the "quit" line.
pub const QUIT: &str = "quit";

/// The menu, as data.
///
/// READS: the current state.
/// WRITES: nothing.
///
/// Ports `buildMenu` from `web/lib/tray-manager.js:153-191`, item for item.
/// Nothing is added and nothing is dropped: the Electron menu is a port,
/// not a redesign.
pub fn describe(state: &MenuState) -> Vec<MenuItem> {
    vec![
        MenuItem::Text {
            id: SHOW_PET,
            label: "显示宠物".to_string(),
            enabled: true,
        },
        MenuItem::Text {
            id: HIDE_PET,
            label: "隐藏宠物".to_string(),
            enabled: true,
        },
        MenuItem::Divider,
        MenuItem::Text {
            id: COUNTDOWN,
            label: state.countdown_text.clone(),
            enabled: false,
        },
        MenuItem::Divider,
        MenuItem::Text {
            id: TOGGLE_PAUSE,
            label: "暂停/继续".to_string(),
            enabled: true,
        },
        MenuItem::Text {
            id: TOGGLE_OVERLAY,
            label: format!(
                "屏幕遮罩: {}",
                if state.overlay_enabled {
                    "开启"
                } else {
                    "关闭"
                }
            ),
            enabled: true,
        },
        MenuItem::Divider,
        MenuItem::SubMenu {
            label: "个性化".to_string(),
            items: vec![
                MenuItem::Text {
                    id: PICK_SLEEP_IMAGE,
                    label: "更换20分钟宠物照".to_string(),
                    enabled: true,
                },
                MenuItem::Text {
                    id: PICK_REST_IMAGE,
                    label: "更换20秒宠物照".to_string(),
                    enabled: true,
                },
                MenuItem::Text {
                    id: PICK_TRAY_ICON,
                    label: "更换顶部图标".to_string(),
                    enabled: true,
                },
                MenuItem::Text {
                    id: PICK_APP_ICON,
                    label: "更换App图标".to_string(),
                    enabled: true,
                },
                MenuItem::Text {
                    id: EDIT_GREETING,
                    label: "修改问候语".to_string(),
                    enabled: true,
                },
            ],
        },
        MenuItem::Divider,
        MenuItem::Text {
            id: DONATION,
            label: "☕ 支持开发者".to_string(),
            enabled: true,
        },
        MenuItem::Divider,
        MenuItem::Text {
            id: QUIT,
            label: "Quit 退出".to_string(),
            enabled: true,
        },
    ]
}

/// The menu, as a menu bar can show it.
///
/// READS: the description.
/// WRITES: nothing.
///
/// This is the step that needs a real menu bar, and so the step that cannot
/// be tested headlessly.
pub fn render(items: &[MenuItem]) -> PopupMenu {
    let mut menu = PopupMenu::new();
    for item in items {
        menu.add(item);
    }
    menu
}

/// One described line, as a menu bar entry.
///
/// READS: nothing.
/// WRITES: nothing.
///
/// This is what turns the description into the `tray-menu` objects, and it
/// is the step that cannot be done without a menu bar.
impl tray_menu::AsEntry for MenuItem {
    fn as_entry(&self) -> EntryKind {
        match self {
            MenuItem::Text { id, label, enabled } => {
                let entry = TextEntry::of(*id, label.clone());
                let entry = if *enabled { entry } else { entry.inactive() };
                EntryKind::Text(entry)
            }
            MenuItem::Divider => EntryKind::Divider,
            MenuItem::SubMenu { label, items } => {
                let mut sub = SubMenu::of(label.clone());
                for item in items {
                    sub.add(item);
                }
                EntryKind::Sub(sub)
            }
        }
    }
}

/// The action a clicked line asks for.
///
/// READS: the id of the clicked line.
/// WRITES: nothing.
///
/// The countdown line is not an action -- it is there to be read, and it
/// cannot be clicked.
pub fn action_of(id: &str) -> Option<TrayAction> {
    match id {
        SHOW_PET => Some(TrayAction::ShowPet),
        HIDE_PET => Some(TrayAction::HidePet),
        TOGGLE_PAUSE => Some(TrayAction::TogglePause),
        TOGGLE_OVERLAY => Some(TrayAction::ToggleOverlay),
        PICK_SLEEP_IMAGE => Some(TrayAction::PickSleepImage),
        PICK_REST_IMAGE => Some(TrayAction::PickRestImage),
        PICK_TRAY_ICON => Some(TrayAction::PickTrayIcon),
        PICK_APP_ICON => Some(TrayAction::PickAppIcon),
        EDIT_GREETING => Some(TrayAction::EditGreeting),
        DONATION => Some(TrayAction::ShowDonation),
        QUIT => Some(TrayAction::Quit),
        _ => None,
    }
}
