// What the host can change: how long the game lasts and how much help the hand hint gives
use std::time::Duration;

use crate::games::{Choice, SettingInfo, SettingKind, Settings};

const GAME_LENGTH: &str = "game_length";
const HAND_HINT: &str = "hand_hint";

pub const SETTINGS: &[SettingInfo] = &[
    SettingInfo {
        id: GAME_LENGTH,
        name: "Game length",
        description: "The most chips when time runs out wins",
        kind: SettingKind::Choice {
            choices: &[
                Choice {
                    id: "short",
                    name: "Short (20 min)",
                },
                Choice {
                    id: "normal",
                    name: "Normal (40 min)",
                },
                Choice {
                    id: "long",
                    name: "Long (60 min)",
                },
            ],
            default: "normal",
        },
    },
    SettingInfo {
        id: HAND_HINT,
        name: "Hand hint",
        description: "What each player is told about their own cards",
        kind: SettingKind::Choice {
            choices: &[
                Choice {
                    id: "off",
                    name: "Off",
                },
                Choice {
                    id: "hand",
                    name: "Your hand",
                },
                Choice {
                    id: "hand_and_aiming",
                    name: "Your hand + aiming for",
                },
            ],
            default: "hand_and_aiming",
        },
    },
];

// How much the hint tells a player
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HandHint {
    Off,
    // The best hand they have now
    Hand,
    // That, and what one more shared card could make it
    HandAndAiming,
}

// How long the game lasts. The room fills in every setting, so normal is only a fallback
pub fn game_length(settings: &Settings) -> Duration {
    let minutes = match choice(settings, GAME_LENGTH) {
        Some("short") => 20,
        Some("long") => 60,
        _ => 40,
    };
    Duration::from_secs(minutes * 60)
}

// The hint as the host left it, with the same kind of fallback
pub fn hand_hint(settings: &Settings) -> HandHint {
    match choice(settings, HAND_HINT) {
        Some("off") => HandHint::Off,
        Some("hand") => HandHint::Hand,
        _ => HandHint::HandAndAiming,
    }
}

fn choice(settings: &Settings, id: &str) -> Option<&'static str> {
    settings.get(id).and_then(|value| value.choice())
}
