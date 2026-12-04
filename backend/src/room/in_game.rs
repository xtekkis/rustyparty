use std::time::Duration;

use serde_json::Value;
use tokio::sync::mpsc::WeakSender;
use tokio::time::Instant;

use super::actor::{RoomCommand, remind};
use super::{Room, RoomState, seconds_until};
use crate::games::{Game, GameCtx, GameInfo};
use crate::protocol::ServerMessage;

// How long the final scores stay on screen
pub(super) const RESULTS_DURATION: Duration = Duration::from_secs(10);

// The words players can react with
pub const REACTIONS: &[&str] = &["ha", "oof", "yes", "ew", "wow"];

// A player's reactions are at least this far apart
pub(super) const REACTION_GAP: Duration = Duration::from_secs(1);

impl Room {
    // Start a fresh game with everyone who has a seat, dealt from the deck that won if it has decks
    pub(super) fn start_game(
        &mut self,
        info: &GameInfo,
        deck: Option<&str>,
        me: &WeakSender<RoomCommand>,
    ) {
        self.games_started += 1;
        let number = self.games_started;

        let mut game = (info.create)(&self.settings, deck);
        let players: Vec<u32> = self.players.iter().map(|player| player.id).collect();
        let mut ctx = GameCtx::default();
        // Anyone whose phone is down right now gets a seat, but isn't waited for or made judge
        for player in self
            .players
            .iter()
            .filter(|player| player.disconnected_since.is_some())
        {
            game.player_away(player.id, &mut ctx);
        }
        game.start(&players, &mut ctx);

        self.state = RoomState::InGame {
            game,
            game_id: info.id,
            number,
            ends_at: None,
        };
        tracing::info!("Game {} started in room {}", info.id, self.code);
        // Phones switch to the game before its first view arrives
        self.broadcast(&self.lobby_message());
        self.run_game_ctx(ctx, number, me);
    }

    // Pass a player's move to the game, or tell them why the game refused it
    pub(super) fn game_action(
        &mut self,
        player_id: u32,
        action: Value,
        me: &WeakSender<RoomCommand>,
    ) {
        let RoomState::InGame { game, number, .. } = &mut self.state else {
            self.send_error(player_id, "not_in_game", "No game is running");
            return;
        };
        let number = *number;

        let mut ctx = GameCtx::default();
        match game.handle_action(player_id, action, &mut ctx) {
            Ok(()) => self.run_game_ctx(ctx, number, me),
            // A refused action has no effects, whatever the game wrote into ctx is dropped
            Err(error) => self.send_error(player_id, error.code, error.message),
        }
    }

    // A reaction goes to everyone, if it's a known word, the game takes one from this player now,
    // and it isn't too soon after their last. Too soon is dropped quietly
    pub(super) fn react(&mut self, player_id: u32, reaction: &str) {
        let Some(&reaction) = REACTIONS.iter().find(|&&known| known == reaction) else {
            self.send_error(player_id, "unknown_reaction", "That reaction doesn't exist");
            return;
        };
        let RoomState::InGame { game, .. } = &self.state else {
            self.send_error(player_id, "not_in_game", "No game is running");
            return;
        };
        if !game.accepts_reaction(player_id) {
            self.send_error(player_id, "cant_react_now", "You can't react right now");
            return;
        }
        let now = Instant::now();
        let Some(player) = self.player_mut(player_id) else {
            return;
        };
        if player
            .last_reaction
            .is_some_and(|last| now.duration_since(last) < REACTION_GAP)
        {
            return;
        }
        player.last_reaction = Some(now);
        self.broadcast(&ServerMessage::Reaction {
            player: player_id,
            reaction,
        });
    }

    // The game decides when they start playing, usually at its next round
    pub(super) fn tell_game_about_late_joiner(
        &mut self,
        player_id: u32,
        me: &WeakSender<RoomCommand>,
    ) {
        self.tell_game(me, |game, ctx| game.player_joined(player_id, ctx));
    }

    // Someone is gone for good, the game may need to cancel a round or end
    pub(super) fn tell_game_about_leaver(&mut self, player_id: u32, me: &WeakSender<RoomCommand>) {
        self.tell_game(me, |game, ctx| game.player_left(player_id, ctx));
    }

    // A phone dropped: the seat is kept, but the game stops waiting for it
    pub(super) fn tell_game_about_away(&mut self, player_id: u32, me: &WeakSender<RoomCommand>) {
        self.tell_game(me, |game, ctx| game.player_away(player_id, ctx));
    }

    pub(super) fn tell_game_about_return(&mut self, player_id: u32, me: &WeakSender<RoomCommand>) {
        self.tell_game(me, |game, ctx| game.player_back(player_id, ctx));
    }

    // Tell the running game something, then carry out what it asks for
    fn tell_game(
        &mut self,
        me: &WeakSender<RoomCommand>,
        tell: impl FnOnce(&mut dyn Game, &mut GameCtx),
    ) {
        let RoomState::InGame { game, number, .. } = &mut self.state else {
            return;
        };
        let number = *number;
        let mut ctx = GameCtx::default();
        tell(game.as_mut(), &mut ctx);
        self.run_game_ctx(ctx, number, me);
    }

    // Carry out what a game asked for: send its messages and start its timers
    pub(super) fn run_game_ctx(
        &mut self,
        ctx: GameCtx,
        game_number: u32,
        me: &WeakSender<RoomCommand>,
    ) {
        self.send_game_messages(ctx.outgoing);
        for (timer, after) in ctx.timers {
            remind(me, after, RoomCommand::GameTimer { game_number, timer });
            if let RoomState::InGame { ends_at, .. } = &mut self.state {
                *ends_at = Some(Instant::now() + after);
            }
        }
        for (timer, after) in ctx.background_timers {
            remind(me, after, RoomCommand::GameTimer { game_number, timer });
        }
        self.send_game_views();
    }

    // Every player gets the game as they are allowed to see it, never someone else's
    pub(super) fn send_game_views(&self) {
        for player in &self.players {
            self.send_game_view_to(player.id);
        }
    }

    pub(super) fn send_game_view_to(&self, player_id: u32) {
        let RoomState::InGame { game, ends_at, .. } = &self.state else {
            return;
        };
        let view = game.view_for(player_id);
        // A finished game counts down to nothing, whatever timer was still running
        let ends_in = ends_at.filter(|_| !game.is_finished()).map(seconds_until);
        self.send_to_player(player_id, ServerMessage::GameView { view, ends_in });
    }

    // Send everyone what the game asked to send, each one wrapped as a game event
    pub(super) fn send_game_messages(&self, outgoing: Vec<Value>) {
        for event in outgoing {
            self.broadcast(&ServerMessage::GameEvent { event });
        }
    }

    // The game says it's over: show the results for a while
    pub(super) fn finish_game_if_over(&mut self, me: &WeakSender<RoomCommand>) {
        let RoomState::InGame {
            game,
            game_id,
            number,
            ..
        } = &self.state
        else {
            return;
        };
        if !game.is_finished() {
            return;
        }

        let (number, game_id) = (*number, *game_id);
        // A winner who has already left isn't in the room to count it
        for winner in game.winners() {
            if let Some(player) = self.player_mut(winner) {
                player.wins += 1;
            }
        }
        self.state = RoomState::Results { number, game_id };
        tracing::info!("Game {number} finished in room {}", self.code);
        self.broadcast(&self.lobby_message());
        self.broadcast(&ServerMessage::Results {
            ends_in: RESULTS_DURATION.as_secs(),
        });
        remind(me, RESULTS_DURATION, RoomCommand::ResultsOver { number });
    }
}
