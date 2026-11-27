//! Behaviour tests for the menu bar menu.
//!
//! Implements `.planning/phases/05-plushie-rust/05-04-PLAN.md`.
//!
//! The menu is described as data first and rendered into `tray-menu`
//! objects second, and it is the description that is tested here -- the
//! rendering needs a real menu bar, and this test suite has no display
//! server and no menu bar.
//!
//! The menu is a port of the Electron tray's
//! (`web/lib/tray-manager.js:153-191`), so the tests check that nothing was
//! added and nothing was dropped.

use eyepet::tray::TrayAction;
use eyepet::tray::menu::{
    COUNTDOWN, DONATION, EDIT_GREETING, HIDE_PET, MenuItem, MenuState, PICK_APP_ICON,
    PICK_REST_IMAGE, PICK_SLEEP_IMAGE, PICK_TRAY_ICON, QUIT, SHOW_PET, TOGGLE_OVERLAY,
    TOGGLE_PAUSE, action_of, describe,
};

/// The labels of the menu, in order, with the dividers left out.
fn labels(items: &[MenuItem]) -> Vec<String> {
    items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Text { label, .. } => Some(label.clone()),
            MenuItem::SubMenu { label, .. } => Some(label.clone()),
            MenuItem::Divider => None,
        })
        .collect()
}

/// The state the menu shows when the app has just started.
fn resting_state() -> MenuState {
    MenuState {
        countdown_text: "倒计时: --:--".to_string(),
        overlay_enabled: true,
    }
}

#[test]
fn the_menu_has_the_same_lines_as_the_electron_one() {
    let items = describe(&resting_state());

    assert_eq!(
        labels(&items),
        vec![
            "显示宠物",
            "隐藏宠物",
            "倒计时: --:--",
            "暂停/继续",
            "屏幕遮罩: 开启",
            "个性化",
            "☕ 支持开发者",
            "Quit 退出",
        ]
    );
}

#[test]
fn the_personalisation_submenu_has_the_same_lines_as_the_electron_one() {
    let items = describe(&resting_state());

    let submenu = items
        .iter()
        .find_map(|item| match item {
            MenuItem::SubMenu { label, items } if label == "个性化" => Some(items),
            _ => None,
        })
        .expect("the menu has a personalisation submenu");

    assert_eq!(
        labels(submenu),
        vec![
            "更换20分钟宠物照",
            "更换20秒宠物照",
            "更换顶部图标",
            "更换App图标",
            "修改问候语",
        ]
    );
}

#[test]
fn the_lines_are_separated_the_way_the_electron_ones_are() {
    let items = describe(&resting_state());

    let dividers = items
        .iter()
        .filter(|item| matches!(item, MenuItem::Divider))
        .count();

    // Five dividers: after the two pet lines, after the countdown, after the
    // overlay line, after the submenu, and after the donation line.
    assert_eq!(dividers, 5);
}

#[test]
fn the_countdown_line_cannot_be_clicked() {
    let items = describe(&resting_state());

    let countdown = items
        .iter()
        .find(|item| matches!(item, MenuItem::Text { id, .. } if *id == COUNTDOWN))
        .expect("the menu has a countdown line");

    assert!(matches!(countdown, MenuItem::Text { enabled: false, .. }));
}

#[test]
fn every_other_line_can_be_clicked() {
    let items = describe(&resting_state());

    for item in &items {
        if let MenuItem::Text { id, enabled, .. } = item
            && *id != COUNTDOWN
        {
            assert!(enabled, "the {id} line should be clickable");
        }
    }
}

#[test]
fn the_countdown_line_shows_the_countdown() {
    let state = MenuState {
        countdown_text: "倒计时: 19:32".to_string(),
        overlay_enabled: true,
    };

    let items = describe(&state);

    assert!(labels(&items).contains(&"倒计时: 19:32".to_string()));
}

#[test]
fn the_overlay_line_says_whether_the_overlay_is_on() {
    let on = describe(&MenuState {
        countdown_text: "倒计时: --:--".to_string(),
        overlay_enabled: true,
    });
    let off = describe(&MenuState {
        countdown_text: "倒计时: --:--".to_string(),
        overlay_enabled: false,
    });

    assert!(labels(&on).contains(&"屏幕遮罩: 开启".to_string()));
    assert!(labels(&off).contains(&"屏幕遮罩: 关闭".to_string()));
}

#[test]
fn every_line_but_the_countdown_has_an_action() {
    let items = describe(&resting_state());

    for item in &items {
        if let MenuItem::Text { id, .. } = item
            && *id != COUNTDOWN
        {
            assert!(action_of(id).is_some(), "the {id} line should do something");
        }
    }
}

#[test]
fn the_lines_map_onto_the_right_actions() {
    assert_eq!(action_of(SHOW_PET), Some(TrayAction::ShowPet));
    assert_eq!(action_of(HIDE_PET), Some(TrayAction::HidePet));
    assert_eq!(action_of(TOGGLE_PAUSE), Some(TrayAction::TogglePause));
    assert_eq!(action_of(TOGGLE_OVERLAY), Some(TrayAction::ToggleOverlay));
    assert_eq!(
        action_of(PICK_SLEEP_IMAGE),
        Some(TrayAction::PickSleepImage)
    );
    assert_eq!(action_of(PICK_REST_IMAGE), Some(TrayAction::PickRestImage));
    assert_eq!(action_of(PICK_TRAY_ICON), Some(TrayAction::PickTrayIcon));
    assert_eq!(action_of(PICK_APP_ICON), Some(TrayAction::PickAppIcon));
    assert_eq!(action_of(EDIT_GREETING), Some(TrayAction::EditGreeting));
    assert_eq!(action_of(DONATION), Some(TrayAction::ShowDonation));
    assert_eq!(action_of(QUIT), Some(TrayAction::Quit));
}

#[test]
fn the_countdown_line_does_nothing() {
    assert_eq!(action_of(COUNTDOWN), None);
}

#[test]
fn an_unknown_line_does_nothing() {
    assert_eq!(action_of("something else"), None);
}
