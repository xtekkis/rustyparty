// The room's task: it takes one command at a time and passes it on
pub mod actor;
// Four-letter room codes
pub mod code;
// Starting the chosen game, passing it actions and timers, then the results
mod in_game;
// Joining, ready, settings, kick, ban and leaving
mod lobby;
// What a nickname may contain, and when two are the same
mod nickname;
// One player, and the token that gets them back in
pub mod player;
// The game vote
pub mod vote;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::Duration;

use tokio::time::Instant;

use crate::games::bad_takes::{POINTS_TO_WIN_DEFAULT, POINTS_TO_WIN_MAX, POINTS_TO_WIN_MIN};
use crate::games::{
    GAMES, Game, GameInfo, GameSettings, GameSettingsInfo, SettingValue, find_game,
};
use crate::protocol::{LobbyPlayer, RoomPhase, RoomSettings, ServerMessage, VoteOption};
use actor::{Connection, send};
pub use nickname::clean_nickname;
use nickname::nickname_key;
use player::{Player, generate_token};

// The most any game allows, so a room can't be flooded with extra players
pub const MAX_ROOM_PLAYERS: usize = 10;
// How long a disconnected player keeps their seat
pub const DISCONNECT_GRACE: Duration = Duration::from_secs(90);
// How long a disconnected host keeps the host role. Shorter, so the room isn't left without one
pub const HOST_AWAY_GRACE: Duration = Duration::from_secs(30);

pub fn is_valid_points_to_win(points: u8) -> bool {
    (POINTS_TO_WIN_MIN..=POINTS_TO_WIN_MAX).contains(&points)
}

// Seconds until a moment, rounded up so half a second left still shows 1
pub fn seconds_until(moment: Instant) -> u64 {
    let left = moment.saturating_duration_since(Instant::now());
    left.as_secs() + u64::from(left.subsec_nanos() > 0)
}

// Where the room is in its cycle: Lobby, Voting, InGame, Results, then back to Lobby
pub enum RoomState {
    Lobby,
    Voting {
        // Player id to the id of the game, or the deck, they picked
        votes: HashMap<u32, &'static str>,
        // Counts up with every vote, so an old time limit can't end a new vote
        number: u32,
        ends_at: Instant,
        // The game whose deck is being picked, none in the game vote
        deck_for: Option<&'static str>,
    },
    InGame {
        game: Box<dyn Game>,
        // Which game it is, so phones that join late or come back know which screens to show
        game_id: &'static str,
        // Counts up with every game, so a timer from an old game can't reach a new one
        number: u32,
        // When the timer the game started last runs out
        ends_at: Option<Instant>,
    },
    Results {
        // The game that just ended, so an old timer can't end a newer results screen
        number: u32,
        game_id: &'static str,
    },
}

// A group of players sharing a room code
pub struct Room {
    pub code: String,
    pub state: RoomState,
    pub players: Vec<Player>,
    // Player id of the host, none while the room is empty
    pub host: Option<u32>,
    pub settings: RoomSettings,
    // Games this room can vote for
    pub games: &'static [GameInfo],
    // Settings the host changed, by game id and setting id. The rest keep their defaults
    changed_settings: HashMap<(&'static str, &'static str), SettingValue>,
    // Tokens of banned players, they can't join this room again
    banned_tokens: HashSet<String>,
    // When the room last had nobody connected, none while someone is
    empty_since: Option<Instant>,
    next_player_id: u32,
    // How many votes and games this room has started, used to number them
    votes_started: u32,
    games_started: u32,
}

impl Room {
    pub fn new(code: String) -> Room {
        Room {
            code,
            state: RoomState::Lobby,
            players: Vec::new(),
            host: None,
            games: &GAMES,
            changed_settings: HashMap::new(),
            settings: RoomSettings {
                points_to_win: POINTS_TO_WIN_DEFAULT,
            },
            banned_tokens: HashSet::new(),
            empty_since: None,
            next_player_id: 1,
            votes_started: 0,
            games_started: 0,
        }
    }

    // The first message a phone gets: who it is, the token that brings it back, and what each
    // game's settings sheet holds
    pub fn welcome(&self, player_id: u32, token: String) -> ServerMessage {
        let settings_info = self
            .games
            .iter()
            .filter(|game| !game.settings.is_empty())
            .map(|game| GameSettingsInfo {
                game: game.id,
                name: game.name,
                settings: game.settings,
            })
            .collect();
        ServerMessage::Welcome {
            player_id,
            token,
            settings_info,
        }
    }

    // Every game's settings, as the host left them. Games without settings are left out
    pub fn game_settings(&self) -> GameSettings {
        self.games
            .iter()
            .filter(|game| !game.settings.is_empty())
            .map(|game| {
                let values = game
                    .settings
                    .iter()
                    .map(|setting| {
                        let value = self
                            .changed_settings
                            .get(&(game.id, setting.id))
                            .copied()
                            .unwrap_or_else(|| setting.kind.default_value());
                        (setting.id, value)
                    })
                    .collect();
                (game.id, values)
            })
            .collect()
    }
    // Who takes over as host: the earliest to join who's connected, or the earliest of all
    // if nobody is
    pub fn next_host(&self) -> Option<u32> {
        let connected = self
            .players
            .iter()
            .filter(|player| Some(player.id) != self.host)
            .find(|player| player.disconnected_since.is_none());
        connected
            .or_else(|| {
                self.players
                    .iter()
                    .find(|player| Some(player.id) != self.host)
            })
            .map(|player| player.id)
    }

    // Nicknames are unique per room, ignoring case and the joiners inside emoji
    pub fn has_nickname(&self, nickname: &str) -> bool {
        let key = nickname_key(nickname);
        self.players
            .iter()
            .any(|player| nickname_key(&player.nickname) == key)
    }

    // Add a player and return them
    pub fn add_player(
        &mut self,
        nickname: String,
        avatar: Option<String>,
        sender: Connection,
    ) -> &Player {
        let id = self.next_player_id;
        self.next_player_id += 1;

        // The first player to join is the host
        if self.host.is_none() {
            self.host = Some(id);
        }

        self.players.push(Player {
            id,
            nickname,
            avatar,
            ready: false,
            disconnected_since: None,
            token: generate_token(),
            sender,
            wins: 0,
            last_reaction: None,
        });
        self.players.last().expect("player was just added")
    }

    // Find a player by id to change them
    pub fn player_mut(&mut self, player_id: u32) -> Option<&mut Player> {
        self.players
            .iter_mut()
            .find(|player| player.id == player_id)
    }

    // Take a player out of the room, false if they weren't in it
    pub fn remove_player(&mut self, player_id: u32) -> bool {
        let count_before = self.players.len();
        self.players.retain(|player| player.id != player_id);

        // Someone who left doesn't get a say
        if let RoomState::Voting { votes, .. } = &mut self.state {
            votes.remove(&player_id);
        }

        // Players are kept in join order, so the first one left joined earliest
        if self.host == Some(player_id) {
            self.host = self.next_host();
        }

        self.players.len() < count_before
    }

    // Give a returning player their seat back, with messages going to their new connection
    pub fn reconnect(&mut self, token: &str, sender: Connection) -> Option<u32> {
        let player = self
            .players
            .iter_mut()
            .find(|player| player.token == token)?;
        player.disconnected_since = None;

        // The newest connection wins, an older one still open is told and closes
        let old_sender = std::mem::replace(&mut player.sender, sender);
        send(&old_sender, ServerMessage::Replaced);

        Some(player.id)
    }

    // Remove a player whose grace period ran out, unless they came back since
    pub fn remove_if_gone_since(&mut self, player_id: u32, since: Instant) -> bool {
        let still_gone = self
            .players
            .iter()
            .any(|player| player.id == player_id && player.disconnected_since == Some(since));
        still_gone && self.remove_player(player_id)
    }

    // Remove a player, they can rejoin
    pub fn kick_player(&mut self, player_id: u32) -> bool {
        self.send_and_remove(player_id, ServerMessage::Kicked)
            .is_some()
    }

    // Remove a player and block their token from rejoining
    pub fn ban_player(&mut self, player_id: u32) -> bool {
        match self.send_and_remove(player_id, ServerMessage::Banned) {
            Some(token) => {
                self.banned_tokens.insert(token);
                true
            }
            None => false,
        }
    }

    pub fn is_banned(&self, token: &str) -> bool {
        self.banned_tokens.contains(token)
    }

    // Tell a player why they're removed, then remove them and return their token
    fn send_and_remove(&mut self, player_id: u32, message: ServerMessage) -> Option<String> {
        let player = self.players.iter().find(|player| player.id == player_id)?;
        // Their connection closes when this arrives
        send(&player.sender, message);
        let token = player.token.clone();
        self.remove_player(player_id);
        Some(token)
    }

    // The games on offer, or the winning game's decks, as everyone sees them
    pub fn vote_message(&self) -> ServerMessage {
        let deck_for = match self.state {
            RoomState::Voting { deck_for, .. } => deck_for,
            _ => None,
        };
        // Everyone with a seat counts, players in their grace period will be in the game too
        let player_count = self.players.len();
        let options = match deck_for.and_then(|id| find_game(self.games, id)) {
            Some(game) => game
                .decks
                .iter()
                .map(|deck| VoteOption {
                    id: deck.id,
                    name: deck.name,
                    description: deck.description,
                    min_players: game.min_players,
                    max_players: game.max_players,
                    available: true,
                    family_friendly: deck.family_friendly,
                })
                .collect(),
            None => self
                .games
                .iter()
                .map(|game| VoteOption {
                    id: game.id,
                    name: game.name,
                    description: game.description,
                    min_players: game.min_players,
                    max_players: game.max_players,
                    available: game.fits(player_count),
                    family_friendly: false,
                })
                .collect(),
        };

        let mut votes: BTreeMap<&'static str, Vec<u32>> = BTreeMap::new();
        let mut ends_in = 0;
        if let RoomState::Voting {
            votes: picks,
            ends_at,
            ..
        } = &self.state
        {
            for (&player_id, &game_id) in picks {
                votes.entry(game_id).or_default().push(player_id);
            }
            ends_in = seconds_until(*ends_at);
        }
        // Same order every time, so the phones don't reshuffle the bubbles
        for voters in votes.values_mut() {
            voters.sort();
        }

        ServerMessage::VoteState {
            options,
            votes,
            ends_in,
            deck_for,
        }
    }

    // Tell everyone who's in the room, and the vote too while one is running
    pub fn broadcast_players(&self) {
        self.broadcast(&self.lobby_message());
        if matches!(self.state, RoomState::Voting { .. }) {
            self.broadcast(&self.vote_message());
        }
    }

    // The lobby as everyone sees it
    pub fn lobby_message(&self) -> ServerMessage {
        let players = self
            .players
            .iter()
            .map(|player| LobbyPlayer {
                id: player.id,
                nickname: player.nickname.clone(),
                avatar: player.avatar.clone(),
                ready: player.ready,
                connected: player.disconnected_since.is_none(),
                reconnect_in: player
                    .disconnected_since
                    .map(|since| seconds_until(since + DISCONNECT_GRACE)),
                wins: player.wins,
            })
            .collect();
        let (phase, game) = match self.state {
            RoomState::Lobby => (RoomPhase::Lobby, None),
            RoomState::Voting { .. } => (RoomPhase::Voting, None),
            RoomState::InGame { game_id, .. } => (RoomPhase::InGame, Some(game_id)),
            RoomState::Results { game_id, .. } => (RoomPhase::Results, Some(game_id)),
        };
        ServerMessage::Lobby {
            players,
            host: self.host,
            settings: self.settings,
            phase,
            game,
            game_fits: self.a_game_fits(),
            game_settings: self.game_settings(),
        }
    }

    // Send a message to every player in the room
    pub fn broadcast(&self, message: &ServerMessage) {
        for player in &self.players {
            send(&player.sender, message.clone());
        }
    }
}

#[cfg(test)]
mod tests;
