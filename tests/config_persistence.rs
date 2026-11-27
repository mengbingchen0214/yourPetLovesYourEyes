//! Behaviour tests for the persisted settings.
//!
//! Implements `.planning/phases/05-plushie-rust/05-02-PLAN.md`.
//!
//! Ports the behaviour of `web/lib/config.js`.

use eyepet::domain::config::{UserConfig, load, save};

mod common;

use common::TempDir;

#[test]
fn a_missing_file_yields_the_defaults() {
    let dir = TempDir::new("missing");
    let config = load(&dir.file("nothing-here.json"));

    assert_eq!(config.sleep_image, None);
    assert_eq!(config.rest_image, None);
    assert_eq!(config.greeting_text, None);
    assert_eq!(config.saved_position, None);
}

#[test]
fn a_malformed_file_yields_the_defaults() {
    let dir = TempDir::new("malformed");
    let path = dir.file("config.json");
    std::fs::write(&path, "{ this is not json").expect("can write the file");

    let config = load(&path);

    assert_eq!(config.sleep_image, None);
    assert_eq!(config.greeting_text, None);
}

#[test]
fn the_overlay_is_on_by_default() {
    let dir = TempDir::new("overlay-default");
    let config = load(&dir.file("nothing-here.json"));

    assert!(config.overlay_enabled);
}

/// The default must be the SAME however the config is produced. If the
/// `Default` impl and the serde default disagreed, a config built in code
/// would behave differently from one read from disk.
#[test]
fn the_default_is_the_same_in_code_and_on_disk() {
    let dir = TempDir::new("default-agreement");
    let path = dir.file("config.json");

    let from_disk = load(&path);
    let in_code = UserConfig::default();

    assert_eq!(from_disk.overlay_enabled, in_code.overlay_enabled);
    assert_eq!(from_disk.greeting_text, in_code.greeting_text);
}

#[test]
fn settings_survive_a_save_and_load() {
    let dir = TempDir::new("round-trip");
    let path = dir.file("config.json");

    let config = UserConfig {
        sleep_image: Some("/tmp/angel.png".to_string()),
        greeting_text: Some("我是安球，阿弥陀佛。".to_string()),
        overlay_enabled: false,
        ..UserConfig::default()
    };

    save(&path, &config).expect("the save succeeds");
    let loaded = load(&path);

    assert_eq!(loaded.sleep_image.as_deref(), Some("/tmp/angel.png"));
    assert_eq!(
        loaded.greeting_text.as_deref(),
        Some("我是安球，阿弥陀佛。")
    );
    assert!(!loaded.overlay_enabled);
}

#[test]
fn a_saved_position_survives_a_save_and_load() {
    let dir = TempDir::new("position");
    let path = dir.file("config.json");

    let config = UserConfig {
        saved_position: Some(eyepet::domain::config::WindowPosition { x: 120.0, y: 340.0 }),
        ..UserConfig::default()
    };

    save(&path, &config).expect("the save succeeds");
    let loaded = load(&path);

    let position = loaded.saved_position.expect("the position was saved");
    assert_eq!(position.x, 120.0);
    assert_eq!(position.y, 340.0);
}

#[test]
fn saving_to_an_unwritable_path_reports_the_failure() {
    let dir = TempDir::new("unwritable");

    // The parent of the settings file is a regular file, so nothing can be
    // written below it. A missing directory would not do: `save` creates the
    // directory, because on a fresh machine the settings directory does not
    // exist yet.
    let blocker = dir.file("not-a-directory");
    std::fs::write(&blocker, "I am a file, not a directory").expect("can write the file");
    let path = blocker.join("config.json");

    let result = save(&path, &UserConfig::default());

    assert!(result.is_err());
}

#[test]
fn saving_creates_the_settings_directory_when_it_is_missing() {
    let dir = TempDir::new("creates-directory");
    let path = dir.file("fresh").join("nested").join("config.json");

    let result = save(&path, &UserConfig::default());

    assert!(
        result.is_ok(),
        "saving should create the directory: {result:?}"
    );
    assert!(path.exists(), "the settings file should be on disk");
    assert!(load(&path).overlay_enabled);
}
