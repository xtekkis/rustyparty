// Dead Man's Hand: no-limit Texas Hold'em with play chips, where going broke isn't the end
// Which hand wins
pub mod evaluator;
// What a player has, and what one more shared card could give them
pub mod hint;
// Every move of chips, in order
pub mod ledger;
// Game length and the hand hint, as the host set them
pub mod settings;
// The table: who sits where, and their chips
pub mod state;

#[cfg(test)]
mod tests;

use std::time::Duration;

use serde_json::{Value, json};

use settings::{HandHint, SETTINGS, game_length, hand_hint};
use state::{Seat, seat_players};

use super::{Game, GameCtx, GameError, GameInfo, PlayerId, Settings, TimerId};

const MIN_PLAYERS: usize = 2;
const MAX_PLAYERS: usize = 10;

// Longer than Bad Takes' results, since there are stats to read
const RESULTS_DURATION: Duration = Duration::from_secs(20);

// Its entry for the vote. Not in GAMES until its screens can play it
pub fn info() -> GameInfo {
    GameInfo {
        id: "dead_mans_hand",
        name: "Dead Man's Hand",
        description: "Texas Hold'em for play chips. Go broke and you come back from the dead.",
        min_players: MIN_PLAYERS,
        max_players: MAX_PLAYERS,
        // No deck to pick, so no deck vote
        decks: &[],
        settings: SETTINGS,
        create,
    }
}

fn create(settings: &Settings, _deck: Option<&str>) -> Box<dyn Game> {
    Box::new(DeadMansHand::new(
        game_length(settings),
        hand_hint(settings),
    ))
}

// The game at the table. Betting and hands come in the next steps
pub struct DeadMansHand {
    // How long until the last hand
    length: Duration,
    // How much each player is told about their own cards
    hint: HandHint,
    // Clockwise round the table, the order the turns go
    seats: Vec<Seat>,
}

impl DeadMansHand {
    // A game nobody has sat down at yet
    fn new(length: Duration, hint: HandHint) -> DeadMansHand {
        DeadMansHand {
            length,
            hint,
            seats: Vec::new(),
        }
    }
}

impl Game for DeadMansHand {
    fn start(&mut self, players: &[PlayerId], _ctx: &mut GameCtx) {
        self.seats = seat_players(players);
    }

    fn handle_action(
        &mut self,
        _player: PlayerId,
        _action: Value,
        _ctx: &mut GameCtx,
    ) -> Result<(), GameError> {
        Err(GameError {
            code: "unknown_action",
            message: "That action doesn't exist in this game",
        })
    }

    fn handle_timer(&mut self, _timer: TimerId, _ctx: &mut GameCtx) {}

    fn player_joined(&mut self, _player: PlayerId, _ctx: &mut GameCtx) {}

    fn player_left(&mut self, _player: PlayerId, _ctx: &mut GameCtx) {}

    fn view_for(&self, _player: PlayerId) -> Value {
        json!({})
    }

    fn is_finished(&self) -> bool {
        false
    }

    fn results_duration(&self) -> Duration {
        RESULTS_DURATION
    }
}
