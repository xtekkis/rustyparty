// Every game lives in its own folder, like games/bad_takes, and is built from three things here:
// - GameInfo: what the vote screen shows, how many players the game takes, and its decks
// - Game: the rules. The room calls it when something happens, and it answers by writing
//   messages and timers into a GameCtx. It never touches the network, real time or the database
// - view_for: the only way something private, like a hand of cards, reaches one player
//
// To add a game: make its folder, implement Game, add its info() to GAMES below, and test it
// on its own the way games/dummy.rs is tested. Nothing in room/ needs to change.
pub mod bad_takes;
// Playing cards for the card games: Dead Man's Hand, and Blackjack later
pub mod cards;
// Poker for a party: Texas Hold'em with play chips
pub mod dead_mans_hand;
// The smallest complete game, used to test the room
#[cfg(test)]
pub mod dummy;

use std::collections::BTreeMap;
use std::sync::LazyLock;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::protocol::SettingInput;

// How long a game's final scores stay on screen, unless it says otherwise
pub const RESULTS_DURATION: Duration = Duration::from_secs(10);

pub type PlayerId = u32;
pub type TimerId = u32;

// Why a player's action was refused, sent back to them as an error
#[derive(Debug, PartialEq)]
pub struct GameError {
    pub code: &'static str,
    pub message: &'static str,
}

// What a game asks the room to do: messages for everyone and timers to start
#[derive(Default)]
pub struct GameCtx {
    pub outgoing: Vec<Value>,
    // Phones count down to the latest of these
    pub timers: Vec<(TimerId, Duration)>,
    // Timers phones don't count down to, like a short wait for a dropped judge
    pub background_timers: Vec<(TimerId, Duration)>,
}

impl GameCtx {
    // Everyone gets it. What only one player may see goes in their view instead
    pub fn broadcast(&mut self, message: Value) {
        self.outgoing.push(message);
    }

    // The room calls handle_timer with this id once the time is up
    pub fn start_timer(&mut self, timer: TimerId, after: Duration) {
        self.timers.push((timer, after));
    }

    // The same, without changing the countdown phones show
    pub fn start_background_timer(&mut self, timer: TimerId, after: Duration) {
        self.background_timers.push((timer, after));
    }
}

// The rules of one game. A game never touches sockets, real timers or the database:
// it reacts to events and writes what should happen into the GameCtx
pub trait Game: Send {
    // Called once, when this game wins the vote
    fn start(&mut self, players: &[PlayerId], ctx: &mut GameCtx);

    // A player did something, like playing a card
    fn handle_action(
        &mut self,
        player: PlayerId,
        action: Value,
        ctx: &mut GameCtx,
    ) -> Result<(), GameError>;

    // A timer this game asked for has run out
    fn handle_timer(&mut self, timer: TimerId, ctx: &mut GameCtx);

    // A late joiner, the game adds them at the start of its next round
    fn player_joined(&mut self, player: PlayerId, ctx: &mut GameCtx);

    // A player left for good: left, kicked, banned, or their grace period ran out
    fn player_left(&mut self, player: PlayerId, ctx: &mut GameCtx);

    // A player's phone dropped. They keep their seat, but nobody should wait for them.
    // Also called just before start for anyone already away
    fn player_away(&mut self, _player: PlayerId, _ctx: &mut GameCtx) {}

    // That phone is back
    fn player_back(&mut self, _player: PlayerId, _ctx: &mut GameCtx) {}

    // What this player is allowed to see right now
    fn view_for(&self, player: PlayerId) -> Value;

    fn is_finished(&self) -> bool;

    // Who won, once the game is finished. Nobody, if it ended with too few players
    fn winners(&self) -> Vec<PlayerId> {
        Vec::new()
    }

    // Whether this player may send a reaction right now. Games without reactions say no
    fn accepts_reaction(&self, _player: PlayerId) -> bool {
        false
    }

    // How long the final scores stay before the room goes back to the lobby
    fn results_duration(&self) -> Duration {
        RESULTS_DURATION
    }
}

// Facts about a game that don't change. The vote screen is built from these
pub struct GameInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub min_players: usize,
    pub max_players: usize,
    // The sets of cards players vote between once this game wins. With fewer than two there's
    // no deck vote
    pub decks: &'static [DeckInfo],
    // What the host can change for this game, in the lobby's settings sheet
    pub settings: &'static [SettingInfo],
    // Makes a fresh game when this one wins the vote, with its settings as the host left them and
    // the deck that won the deck vote
    pub create: fn(&Settings, Option<&str>) -> Box<dyn Game>,
}

// A set of cards for a game, as the deck vote shows it
pub struct DeckInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    // Fine for kids, so its card can say so
    pub family_friendly: bool,
}

// A setting the host can change for one game, as the settings sheet shows it
#[derive(Debug, PartialEq, Serialize)]
pub struct SettingInfo {
    pub id: &'static str,
    pub name: &'static str,
    // A short line under the name
    pub description: &'static str,
    pub kind: SettingKind,
}

// What a setting's values can be
#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SettingKind {
    // A whole number from min to max, like points to win
    Number {
        min: u8,
        max: u8,
        default: u8,
    },
    // One of a few named choices, like a game's length
    Choice {
        choices: &'static [Choice],
        default: &'static str,
    },
}

// One of a setting's choices
#[derive(Debug, PartialEq, Serialize)]
pub struct Choice {
    pub id: &'static str,
    pub name: &'static str,
}

impl SettingKind {
    // The value as the setting keeps it, or none if the setting can't take it
    pub fn accept(&self, input: &SettingInput) -> Option<SettingValue> {
        match (self, input) {
            (SettingKind::Number { min, max, .. }, SettingInput::Number(number))
                if (*min..=*max).contains(number) =>
            {
                Some(SettingValue::Number(*number))
            }
            (SettingKind::Choice { choices, .. }, SettingInput::Choice(id)) => choices
                .iter()
                .find(|choice| choice.id == id)
                .map(|choice| SettingValue::Choice(choice.id)),
            _ => None,
        }
    }

    // What the setting is until the host changes it
    pub fn default_value(&self) -> SettingValue {
        match self {
            SettingKind::Number { default, .. } => SettingValue::Number(*default),
            SettingKind::Choice { default, .. } => SettingValue::Choice(default),
        }
    }
}

// A setting's value: a number, or the id of a choice
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SettingValue {
    Number(u8),
    Choice(&'static str),
}

// A game's part of the settings sheet: its name and what the host can change
#[derive(Debug, Clone, Serialize)]
pub struct GameSettingsInfo {
    pub game: &'static str,
    pub name: &'static str,
    pub settings: &'static [SettingInfo],
}

impl SettingValue {
    // The number, if this is a number setting
    pub fn number(self) -> Option<u8> {
        match self {
            SettingValue::Number(number) => Some(number),
            SettingValue::Choice(_) => None,
        }
    }

    // The id of the choice, if this is a choice setting
    pub fn choice(self) -> Option<&'static str> {
        match self {
            SettingValue::Choice(id) => Some(id),
            SettingValue::Number(_) => None,
        }
    }
}

// One game's settings by setting id, every one filled in
pub type Settings = BTreeMap<&'static str, SettingValue>;

// Each game's settings by game id
pub type GameSettings = BTreeMap<&'static str, Settings>;

impl GameInfo {
    // Whether this many players can play it
    pub fn fits(&self, players: usize) -> bool {
        (self.min_players..=self.max_players).contains(&players)
    }
}

// Every game players can vote for, built on first use because some limits depend on the cards
pub static GAMES: LazyLock<Vec<GameInfo>> = LazyLock::new(|| vec![bad_takes::info()]);

pub fn find_game<'a>(games: &'a [GameInfo], id: &str) -> Option<&'a GameInfo> {
    games.iter().find(|game| game.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ctx_collects_messages_and_timers_in_order() {
        let mut ctx = GameCtx::default();
        ctx.broadcast(json!({ "round": 1 }));
        ctx.broadcast(json!({ "event": "submitted", "player": 2 }));
        ctx.start_timer(1, Duration::from_secs(60));

        assert_eq!(
            ctx.outgoing,
            [
                json!({ "round": 1 }),
                json!({ "event": "submitted", "player": 2 }),
            ]
        );
        assert_eq!(ctx.timers, [(1, Duration::from_secs(60))]);
    }

    fn test_info(id: &'static str, min_players: usize, max_players: usize) -> GameInfo {
        GameInfo {
            id,
            name: "Test",
            description: "A game for tests",
            min_players,
            max_players,
            decks: &[],
            settings: &[],
            create: |_, _| unreachable!("not started in these tests"),
        }
    }

    #[test]
    fn game_fits_its_player_limits() {
        let game = test_info("test", 3, 10);
        assert!(!game.fits(2));
        assert!(game.fits(3));
        assert!(game.fits(10));
        assert!(!game.fits(11));
    }

    #[test]
    fn settings_reach_the_phone_as_the_sheet_needs_them() {
        let settings = serde_json::to_value(bad_takes::info().settings).unwrap();
        assert_eq!(
            settings,
            json!([{
                "id": "points_to_win",
                "name": "Points to win",
                "description": "The first to this many points wins the game",
                "kind": { "type": "number", "min": 3, "max": 15, "default": 7 },
            }])
        );

        let length = SettingInfo {
            id: "length",
            name: "Game length",
            description: "A test choice",
            kind: SettingKind::Choice {
                choices: &[
                    Choice {
                        id: "short",
                        name: "Short",
                    },
                    Choice {
                        id: "long",
                        name: "Long",
                    },
                ],
                default: "short",
            },
        };
        assert_eq!(
            serde_json::to_value(&length).unwrap()["kind"],
            json!({
                "type": "choice",
                "choices": [{ "id": "short", "name": "Short" }, { "id": "long", "name": "Long" }],
                "default": "short",
            })
        );
    }

    #[test]
    fn games_are_found_by_id() {
        let games = [test_info("first", 3, 10), test_info("second", 2, 8)];
        assert_eq!(
            find_game(&games, "second").map(|game| game.id),
            Some("second")
        );
        assert!(find_game(&games, "missing").is_none());
    }
}
