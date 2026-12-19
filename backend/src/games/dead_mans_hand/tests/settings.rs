// What the host can change, and what the game makes of it
use std::time::Duration;

use crate::games::dead_mans_hand::settings::{HandHint, SETTINGS, game_length, hand_hint};
use crate::games::{SettingInfo, SettingKind, SettingValue, Settings};
use crate::protocol::SettingInput;

fn setting(id: &str) -> &'static SettingInfo {
    SETTINGS
        .iter()
        .find(|setting| setting.id == id)
        .expect("a setting")
}

// The game's settings with one of them changed the way the room does it
fn with(id: &str, choice: &str) -> Settings {
    let mut settings = defaults();
    let setting = setting(id);
    let value = setting
        .kind
        .accept(&SettingInput::Choice(choice.to_string()))
        .expect("one of its choices");
    settings.insert(setting.id, value);
    settings
}

fn defaults() -> Settings {
    SETTINGS
        .iter()
        .map(|setting| (setting.id, setting.kind.default_value()))
        .collect()
}

#[test]
fn both_settings_have_three_choices_and_a_default_among_them() {
    assert_eq!(SETTINGS.len(), 2);
    for setting in SETTINGS {
        let SettingKind::Choice { choices, default } = &setting.kind else {
            panic!("{} isn't a choice", setting.id);
        };
        assert_eq!(choices.len(), 3, "{}", setting.id);
        assert!(choices.iter().any(|choice| choice.id == *default));
    }
}

#[test]
fn a_game_is_normal_length_with_the_full_hint_until_the_host_changes_it() {
    let settings = defaults();
    assert_eq!(settings["game_length"], SettingValue::Choice("normal"));
    assert_eq!(game_length(&settings), Duration::from_secs(40 * 60));
    assert_eq!(hand_hint(&settings), HandHint::HandAndAiming);
}

#[test]
fn each_game_length_lasts_the_minutes_it_says() {
    for (choice, minutes) in [("short", 20), ("normal", 40), ("long", 60)] {
        let length = game_length(&with("game_length", choice));
        assert_eq!(length, Duration::from_secs(minutes * 60), "{choice}");
    }
}

#[test]
fn each_hint_choice_gives_its_own_hint() {
    for (choice, hint) in [
        ("off", HandHint::Off),
        ("hand", HandHint::Hand),
        ("hand_and_aiming", HandHint::HandAndAiming),
    ] {
        assert_eq!(hand_hint(&with("hand_hint", choice)), hint, "{choice}");
    }
}
