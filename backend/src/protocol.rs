use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::games::{GameSettings, GameSettingsInfo};

// Messages from a player's phone to the server
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    Join {
        room: String,
        nickname: String,
        avatar: Option<String>,
        token: Option<String>,
    },
    SetAvatar {
        avatar: Option<String>,
    },
    Ready {
        ready: bool,
    },
    Vote {
        game: String,
    },
    // A vote in the deck vote that follows the game vote
    VoteDeck {
        deck: String,
    },
    // One of the reaction words, while the game takes them
    React {
        reaction: String,
    },
    RoomSettings {
        points_to_win: u8,
    },
    // The host changes one of a game's settings
    GameSetting {
        game: String,
        setting: String,
        value: SettingInput,
    },
    GameAction {
        action: serde_json::Value,
    },
    Kick {
        player_id: u32,
    },
    Ban {
        player_id: u32,
    },
    Leave,
}

// A player as everyone in the lobby sees them
#[derive(Debug, Clone, Serialize)]
pub struct LobbyPlayer {
    pub id: u32,
    pub nickname: String,
    pub avatar: Option<String>,
    pub ready: bool,
    pub connected: bool,
    // Seconds a disconnected player has left to come back
    pub reconnect_in: Option<u64>,
    // Games won since they joined the room
    pub wins: u32,
}

// A game players can vote for
#[derive(Debug, Clone, Serialize)]
pub struct VoteOption {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub min_players: usize,
    pub max_players: usize,
    // False when the room has too few or too many players for it
    pub available: bool,
    // A deck that's fine for kids. Always false for games
    pub family_friendly: bool,
}

// Room settings the host can change
#[derive(Debug, Clone, Copy, Serialize)]
pub struct RoomSettings {
    pub points_to_win: u8,
}

// A setting's new value from the host's phone: a number, or the id of a choice
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum SettingInput {
    Number(u8),
    Choice(String),
}

// Which part of its cycle a room is in
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RoomPhase {
    Lobby,
    Voting,
    InGame,
    Results,
}

// Messages from the server to a player's phone
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMessage {
    Welcome {
        player_id: u32,
        token: String,
        // What each game lets the host change, for the settings sheet. It never changes, so it's
        // sent once
        settings_info: Vec<GameSettingsInfo>,
    },
    Lobby {
        players: Vec<LobbyPlayer>,
        host: Option<u32>,
        settings: RoomSettings,
        // Sent again every time it changes, so the latest lobby message says where the room is
        phase: RoomPhase,
        // The running game's id, while the room is in a game or showing its results
        game: Option<&'static str>,
        // False when no game fits the players here, so Ready can say why no vote starts
        game_fits: bool,
        // Each game's settings as the host left them, by game id then setting id
        game_settings: GameSettings,
    },
    VoteState {
        options: Vec<VoteOption>,
        // Game or deck id to the ids of the players who voted for it
        votes: BTreeMap<&'static str, Vec<u32>>,
        // Seconds until voting closes
        ends_in: u64,
        // The game whose deck is being picked, none in the game vote
        deck_for: Option<&'static str>,
    },
    VoteResult {
        game: String,
        // The deck that won, none at the end of the game vote
        deck: Option<String>,
        tie_break: bool,
    },
    GameView {
        view: serde_json::Value,
        // Seconds left on the game's latest timer. A screen with no countdown just doesn't show it
        ends_in: Option<u64>,
    },
    // Something a game sent, like a round result
    GameEvent {
        event: serde_json::Value,
    },
    // Someone reacted, sent to everyone in the room
    Reaction {
        player: u32,
        reaction: &'static str,
    },
    // The game is over, the phone shows the final scores from the last game view
    Results {
        ends_in: u64,
    },
    Error {
        code: String,
        message: String,
    },
    Replaced,
    Kicked,
    Banned,
    // This connection sent too much too fast and some of it was dropped. Not an answer to
    // anything, so it can't be mistaken for one
    SlowDown,
}

impl ServerMessage {
    // Error with a fixed code for the app and a text to show
    pub fn error(code: &str, message: &str) -> ServerMessage {
        ServerMessage::Error {
            code: code.to_string(),
            message: message.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_join() {
        let text = r#"{ "type": "join", "room": "KXTP", "nickname": "Alex", "avatar": "fox", "token": null }"#;
        let message: ClientMessage = serde_json::from_str(text).unwrap();

        match message {
            ClientMessage::Join {
                room,
                nickname,
                avatar,
                token,
            } => {
                assert_eq!(room, "KXTP");
                assert_eq!(nickname, "Alex");
                assert_eq!(avatar.as_deref(), Some("fox"));
                assert_eq!(token, None);
            }
            other => panic!("expected join, got {other:?}"),
        }
    }

    #[test]
    fn parses_message_without_fields() {
        let message: ClientMessage = serde_json::from_str(r#"{ "type": "leave" }"#).unwrap();
        assert!(matches!(message, ClientMessage::Leave));
    }

    #[test]
    fn rejects_unknown_type() {
        let result = serde_json::from_str::<ClientMessage>(r#"{ "type": "dance" }"#);
        assert!(result.is_err());
    }

    #[test]
    fn writes_error() {
        let message = ServerMessage::Error {
            code: "nickname_taken".to_string(),
            message: "That nickname is taken".to_string(),
        };
        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(
            value,
            json!({ "type": "error", "code": "nickname_taken", "message": "That nickname is taken" })
        );
    }

    #[test]
    fn writes_message_without_fields() {
        let value = serde_json::to_value(&ServerMessage::Kicked).unwrap();
        assert_eq!(value, json!({ "type": "kicked" }));
    }
}
