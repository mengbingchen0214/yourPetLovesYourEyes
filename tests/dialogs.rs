//! Headless tests for the two windows the menu bar can open.
//!
//! Implements `.planning/phases/05-plushie-rust/05-05-PLAN.md`.
//!
//! These run against plushie's `TestSession`, which needs no display
//! server: a window that is in the view list exists, and a window that is
//! not has been closed.

mod common;

use common::TempDir;
use eyepet::app::dialog::{
    DONATION_AMOUNT, DONATION_AMOUNT_ID, DONATION_QR_ID, GREETING_CANCEL_ID, GREETING_INPUT_ID,
    GREETING_OK_ID,
};
use eyepet::app::{EyePet, GREETING_TEXT_ID};
use eyepet::domain::clock::FixedClock;
use plushie::test::TestSession;

/// The instant the tests start from.
const NOW: i64 = 1_700_000_000_000;

/// A session with a clock the test controls, and the settings on disk.
///
/// The settings are read from the file, the way the app reads them when it
/// starts, so a second session in the same directory is a restart.
fn start_session(dir: &TempDir) -> TestSession<EyePet> {
    let mut session = TestSession::<EyePet>::start();
    let model = session.model_mut();
    model.clock = Box::new(FixedClock::starting_at(NOW));
    model.config = eyepet::domain::config::load(&dir.file("config.json"));
    model.settings_path = dir.file("config.json");
    session.rerender();
    session
}

/// The text in the greeting field.
fn field_text(session: &TestSession<EyePet>) -> String {
    session
        .prop_str(GREETING_INPUT_ID, "value")
        .expect("the greeting field has a value")
}

#[test]
fn there_is_no_greeting_dialog_until_it_is_asked_for() {
    let dir = TempDir::new("no-greeting-dialog");
    let session = start_session(&dir);

    session.assert_not_exists(GREETING_INPUT_ID);
}

#[test]
fn opening_the_greeting_dialog_shows_a_field_with_the_current_greeting() {
    let dir = TempDir::new("greeting-dialog");
    let mut session = start_session(&dir);
    session.model_mut().config.greeting_text = Some("该看远处了".to_string());

    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.assert_exists(GREETING_INPUT_ID);
    assert_eq!(field_text(&session), "该看远处了");
}

#[test]
fn the_greeting_dialog_starts_with_the_default_greeting() {
    let dir = TempDir::new("greeting-default");
    let mut session = start_session(&dir);

    session.model_mut().open_greeting_dialog();
    session.rerender();

    assert_eq!(field_text(&session), "我是安球，阿弥陀佛。");
}

#[test]
fn typing_in_the_field_puts_the_new_text_in_the_field() {
    let dir = TempDir::new("greeting-typing");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.type_text(GREETING_INPUT_ID, "该看远处了");

    assert_eq!(field_text(&session), "该看远处了");
}

#[test]
fn confirming_the_greeting_saves_it() {
    let dir = TempDir::new("greeting-confirm");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.type_text(GREETING_INPUT_ID, "该看远处了");
    session.click(GREETING_OK_ID);

    assert_eq!(
        session.model().config.greeting_text.as_deref(),
        Some("该看远处了")
    );
}

#[test]
fn the_confirmed_greeting_is_written_to_disk() {
    let dir = TempDir::new("greeting-on-disk");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.type_text(GREETING_INPUT_ID, "该看远处了");
    session.click(GREETING_OK_ID);

    let saved = eyepet::domain::config::load(&dir.file("config.json"));
    assert_eq!(saved.greeting_text.as_deref(), Some("该看远处了"));
}

#[test]
fn the_confirmed_greeting_survives_a_restart() {
    let dir = TempDir::new("greeting-restart");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.type_text(GREETING_INPUT_ID, "该看远处了");
    session.click(GREETING_OK_ID);

    // A restart is a new session reading the settings file.
    let mut restarted = start_session(&dir);
    restarted.rerender();

    restarted.assert_text(GREETING_TEXT_ID, "该看远处了");
}

#[test]
fn the_greeting_dialog_closes_when_the_greeting_is_confirmed() {
    let dir = TempDir::new("greeting-closed");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();
    session.assert_exists(GREETING_INPUT_ID);

    session.click(GREETING_OK_ID);

    session.assert_not_exists(GREETING_INPUT_ID);
}

#[test]
fn cancelling_the_greeting_changes_nothing() {
    let dir = TempDir::new("greeting-cancel");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.type_text(GREETING_INPUT_ID, "写了又不要了");
    session.click(GREETING_CANCEL_ID);

    assert_eq!(session.model().config.greeting_text, None);
    session.assert_not_exists(GREETING_INPUT_ID);
}

#[test]
fn an_emptied_greeting_falls_back_to_the_default() {
    let dir = TempDir::new("greeting-emptied");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.type_text(GREETING_INPUT_ID, "");
    session.click(GREETING_OK_ID);

    assert_eq!(session.model().config.greeting_text, None);
    session.assert_text(GREETING_TEXT_ID, "我是安球，阿弥陀佛。");
}

#[test]
fn pressing_enter_in_the_field_confirms_the_greeting() {
    let dir = TempDir::new("greeting-enter");
    let mut session = start_session(&dir);
    session.model_mut().open_greeting_dialog();
    session.rerender();

    session.type_text(GREETING_INPUT_ID, "该看远处了");
    session.submit(GREETING_INPUT_ID);

    assert_eq!(
        session.model().config.greeting_text.as_deref(),
        Some("该看远处了")
    );
    session.assert_not_exists(GREETING_INPUT_ID);
}

#[test]
fn there_is_no_donation_dialog_until_it_is_asked_for() {
    let dir = TempDir::new("no-donation-dialog");
    let session = start_session(&dir);

    session.assert_not_exists(DONATION_QR_ID);
}

#[test]
fn the_donation_dialog_shows_the_qr_code_and_the_amount() {
    let dir = TempDir::new("donation-dialog");
    let mut session = start_session(&dir);

    session.model_mut().open_donation_dialog();
    session.rerender();

    session.assert_exists(DONATION_QR_ID);
    session.assert_exists(DONATION_AMOUNT_ID);
    session.assert_text(DONATION_AMOUNT_ID, DONATION_AMOUNT);
}

#[test]
fn the_qr_code_points_at_the_bundled_image() {
    let dir = TempDir::new("donation-qr");
    let mut session = start_session(&dir);

    session.model_mut().open_donation_dialog();
    session.rerender();

    let source = session
        .prop_str(DONATION_QR_ID, "source")
        .expect("the QR code has a source");
    assert!(
        source.ends_with("donation-qrcode.jpeg"),
        "the QR code should be the bundled image, not {source}"
    );
}

#[test]
fn the_donation_dialog_has_a_cancel_way_out() {
    let dir = TempDir::new("donation-close");
    let mut session = start_session(&dir);

    session.model_mut().open_donation_dialog();
    session.rerender();
    session.assert_exists(DONATION_QR_ID);

    // The donation window has no buttons of its own, but the window's
    // close button has to close it: the window leaves the view list.
    session.model_mut().cancel_dialog();
    session.rerender();

    session.assert_not_exists(DONATION_QR_ID);
}
