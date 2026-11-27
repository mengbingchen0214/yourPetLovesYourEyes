//! Headless tests for the plushie view layer.
//!
//! Implements `.planning/phases/05-plushie-rust/05-03-PLAN.md`.
//!
//! These run against plushie's `TestSession`, which needs no display
//! server. The clock is a `FixedClock` and the settings are the defaults,
//! so the twenty-minute cycle is driven in microseconds rather than waited
//! out.

mod common;

use common::TempDir;
use eyepet::app::{EyePet, GREETING_START_ID, GREETING_TEXT_ID, PET_SPRITE_ID, TICK_TAG};
use eyepet::domain::clock::FixedClock;
use eyepet::domain::config::UserConfig;
use eyepet::domain::cycle::{REST_DURATION_MILLIS, SLEEP_DURATION_MILLIS};
use eyepet::domain::state::PetState;
use plushie::event::{Event, TimerEvent, WindowEvent, WindowEventType};
use plushie::test::TestSession;

/// The instant the tests start from.
const NOW: i64 = 1_700_000_000_000;

/// A session with a clock the test controls and known settings.
fn session(dir: &TempDir) -> TestSession<EyePet> {
    let mut session = TestSession::<EyePet>::start();
    let model = session.model_mut();
    model.clock = Box::new(FixedClock::starting_at(NOW));
    model.config = UserConfig::default();
    model.settings_path = dir.file("config.json");
    session.rerender();
    session
}

/// Move the app's clock to a given instant.
fn set_time(session: &mut TestSession<EyePet>, now: i64) {
    session.model_mut().clock = Box::new(FixedClock::starting_at(now));
}

/// Fire the app's once-a-second tick, with the clock at a given instant.
fn tick(session: &mut TestSession<EyePet>, now: i64) {
    set_time(session, now);
    session.dispatch(Event::Timer(TimerEvent {
        tag: TICK_TAG.to_string(),
        timestamp: now as u64,
    }));
}

/// Pause the cycle, or resume it if it is already paused.
fn toggle_pause(session: &mut TestSession<EyePet>) {
    session.model_mut().toggle_pause();
    session.rerender();
}

/// The picture the pet is showing, as the file name at the end of its path.
fn shown_image(session: &TestSession<EyePet>) -> String {
    session
        .prop_str("pet_image", "source")
        .expect("the pet picture has a source")
        .rsplit('/')
        .next()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn the_pet_window_is_visible_from_the_start() {
    // A derived `Default` for the view state would hide the pet window
    // until something showed it -- and nothing does, because the Electron
    // version creates the window already visible.
    let dir = TempDir::new("visible");
    let session = session(&dir);

    assert!(session.model().view.pet_visible);
}

#[test]
fn there_is_no_countdown_before_the_cycle_starts() {
    let dir = TempDir::new("no-countdown");
    let session = session(&dir);

    assert_eq!(session.model().view.countdown_text, "--:--");
}

#[test]
fn the_greeting_card_is_shown_on_launch() {
    let dir = TempDir::new("greeting");
    let session = session(&dir);

    session.assert_exists(GREETING_TEXT_ID);
    session.assert_text(GREETING_TEXT_ID, "我是安球，阿弥陀佛。");
    session.assert_exists(GREETING_START_ID);
}

#[test]
fn the_greeting_says_what_the_user_wrote() {
    let dir = TempDir::new("custom-greeting");
    let mut session = session(&dir);
    session.model_mut().config.greeting_text = Some("该看远处了".to_string());
    session.rerender();

    session.assert_text(GREETING_TEXT_ID, "该看远处了");
}

#[test]
fn clicking_start_begins_the_work_phase() {
    let dir = TempDir::new("start");
    let mut session = session(&dir);

    session.click(GREETING_START_ID);

    assert_eq!(session.model().cycle.state(), PetState::Sleeping);
    session.assert_not_exists(GREETING_TEXT_ID);
    session.assert_exists(PET_SPRITE_ID);
}

#[test]
fn the_pet_shows_the_sleep_picture_while_it_works() {
    let dir = TempDir::new("sleep-picture");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    assert_eq!(shown_image(&session), "angel.png");
}

#[test]
fn the_pet_shows_the_wake_up_picture_while_it_rests() {
    let dir = TempDir::new("rest-picture");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    tick(&mut session, NOW + SLEEP_DURATION_MILLIS);

    assert_eq!(session.model().cycle.state(), PetState::Resting);
    assert_eq!(shown_image(&session), "angel-wakeup.png");
}

#[test]
fn the_overlay_is_absent_while_the_pet_works() {
    let dir = TempDir::new("no-overlay");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    session.assert_not_exists("overlay_scrim");
}

#[test]
fn the_overlay_covers_the_screen_during_the_rest_phase() {
    let dir = TempDir::new("overlay");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    tick(&mut session, NOW + SLEEP_DURATION_MILLIS);

    session.assert_exists("overlay_scrim");
    session.assert_exists("overlay_countdown");
}

#[test]
fn the_overlay_goes_away_when_the_rest_is_over() {
    let dir = TempDir::new("overlay-away");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    tick(&mut session, NOW + SLEEP_DURATION_MILLIS);
    assert!(session.model().view.overlay_visible);

    tick(
        &mut session,
        NOW + SLEEP_DURATION_MILLIS + REST_DURATION_MILLIS,
    );

    assert!(!session.model().view.overlay_visible);
    session.assert_not_exists("overlay_scrim");
}

#[test]
fn the_cycle_count_goes_up_after_a_rest() {
    let dir = TempDir::new("cycle-count");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    tick(&mut session, NOW + SLEEP_DURATION_MILLIS);

    assert_eq!(session.model().cycle.count(), 1);
}

#[test]
fn the_countdown_counts_the_time_left() {
    let dir = TempDir::new("countdown");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    assert_eq!(session.model().view.countdown_text, "20:00");

    tick(&mut session, NOW + 60_000);

    assert_eq!(session.model().view.countdown_text, "19:00");
}

#[test]
fn the_countdown_stops_when_the_cycle_is_paused() {
    let dir = TempDir::new("paused-countdown");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    toggle_pause(&mut session);

    assert_eq!(session.model().cycle.state(), PetState::Paused);
    assert_eq!(session.model().view.countdown_text, "已暂停");
    session.assert_exists("pause_sheet");
}

#[test]
fn resuming_puts_the_remaining_time_back() {
    let dir = TempDir::new("resume");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    tick(&mut session, NOW + 60_000);
    toggle_pause(&mut session);
    toggle_pause(&mut session);

    assert_eq!(session.model().cycle.state(), PetState::Sleeping);
    assert_eq!(session.model().view.countdown_text, "19:00");
}

#[test]
fn the_overlay_is_taken_down_when_the_cycle_is_paused() {
    let dir = TempDir::new("paused-overlay");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);
    tick(&mut session, NOW + SLEEP_DURATION_MILLIS);

    toggle_pause(&mut session);

    assert!(!session.model().view.overlay_visible);
    session.assert_not_exists("overlay_scrim");
}

#[test]
fn the_pet_keeps_the_place_it_was_dragged_to() {
    let dir = TempDir::new("dragged");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    session.dispatch(Event::Window(WindowEvent {
        event_type: WindowEventType::Moved,
        window_id: "pet".to_string(),
        x: Some(321.0),
        y: Some(654.0),
        width: None,
        height: None,
        path: None,
        scale_factor: None,
    }));

    let position = session
        .model()
        .config
        .saved_position
        .expect("the position was remembered");
    assert_eq!(position.x, 321.0);
    assert_eq!(position.y, 654.0);
}

#[test]
fn the_place_the_pet_was_dragged_to_is_written_to_disk() {
    let dir = TempDir::new("dragged-written");
    let mut session = session(&dir);
    session.click(GREETING_START_ID);

    session.dispatch(Event::Window(WindowEvent {
        event_type: WindowEventType::Moved,
        window_id: "pet".to_string(),
        x: Some(11.0),
        y: Some(22.0),
        width: None,
        height: None,
        path: None,
        scale_factor: None,
    }));

    let saved = eyepet::domain::config::load(&dir.file("config.json"));
    let position = saved.saved_position.expect("the position was written");
    assert_eq!(position.x, 11.0);
    assert_eq!(position.y, 22.0);
}
