use std::collections::HashMap;
use std::time::Duration;

use rand::{Rng, RngExt};
use tokio::sync::mpsc::WeakSender;
use tokio::time::Instant;

use super::actor::{RoomCommand, remind};
use super::{Room, RoomState};
use crate::games::find_game;
use crate::protocol::ServerMessage;

// How long players have to vote
pub(super) const VOTE_DURATION: Duration = Duration::from_secs(30);

// The game, or the deck, that won the vote
#[derive(Debug, PartialEq)]
pub struct Winner {
    pub choice: &'static str,
    // True when several had the most votes and one was picked at random
    pub tie_break: bool,
}

// The choice with the most votes, a random one of them on a tie, none if nobody voted
pub fn pick_winner(votes: &HashMap<u32, &'static str>, rng: &mut impl Rng) -> Option<Winner> {
    let mut counts: HashMap<&'static str, usize> = HashMap::new();
    for &choice in votes.values() {
        *counts.entry(choice).or_default() += 1;
    }

    let most = counts.values().copied().max()?;
    let mut leaders: Vec<&'static str> = counts
        .into_iter()
        .filter(|&(_, count)| count == most)
        .map(|(choice, _)| choice)
        .collect();
    // A map has no fixed order, sort so the same random number always picks the same one
    leaders.sort();

    let choice = leaders[rng.random_range(0..leaders.len())];
    Some(Winner {
        choice,
        tie_break: leaders.len() > 1,
    })
}

impl Room {
    pub(super) fn vote(&mut self, player_id: u32, game_id: &str) {
        let RoomState::Voting { deck_for, .. } = self.state else {
            self.send_error(player_id, "not_voting", "Voting isn't open");
            return;
        };
        if deck_for.is_some() {
            self.send_error(
                player_id,
                "voting_for_a_deck",
                "Everyone is picking a deck now",
            );
            return;
        }
        let Some(game) = find_game(self.games, game_id) else {
            self.send_error(player_id, "unknown_game", "That game doesn't exist");
            return;
        };
        if !game.fits(self.players.len()) {
            self.send_error(
                player_id,
                "game_not_available",
                "That game doesn't fit the number of players",
            );
            return;
        }

        if let RoomState::Voting { votes, .. } = &mut self.state {
            votes.insert(player_id, game.id);
        }
        self.broadcast(&self.vote_message());
    }

    // A vote for one of the winning game's decks
    pub(super) fn vote_deck(&mut self, player_id: u32, deck_id: &str) {
        let RoomState::Voting {
            deck_for: Some(game_id),
            ..
        } = self.state
        else {
            self.send_error(
                player_id,
                "not_voting_for_a_deck",
                "Nobody is picking a deck now",
            );
            return;
        };
        let deck = find_game(self.games, game_id)
            .and_then(|game| game.decks.iter().find(|deck| deck.id == deck_id));
        let Some(deck) = deck else {
            self.send_error(player_id, "unknown_deck", "That deck doesn't exist");
            return;
        };

        if let RoomState::Voting { votes, .. } = &mut self.state {
            votes.insert(player_id, deck.id);
        }
        self.broadcast(&self.vote_message());
    }

    // Everyone connected is ready and some game fits them: start the game vote
    pub(super) fn start_vote_if_ready(&mut self, me: &WeakSender<RoomCommand>) {
        if !matches!(self.state, RoomState::Lobby) {
            return;
        }
        // Players in their grace period don't hold up the others
        let everyone_ready = self
            .players
            .iter()
            .filter(|player| player.disconnected_since.is_none())
            .all(|player| player.ready);
        if !everyone_ready || !self.a_game_fits() {
            return;
        }

        self.open_vote(None, me);
        tracing::info!("Voting started in room {}", self.code);
        // The new phase, then the vote itself
        self.broadcast_players();
    }

    // Some game fits everyone with a seat, as the vote shows it, and enough of them are here
    pub(super) fn a_game_fits(&self) -> bool {
        let seated = self.players.len();
        let here = self
            .players
            .iter()
            .filter(|player| player.disconnected_since.is_none())
            .count();
        self.games
            .iter()
            .any(|game| game.fits(seated) && here >= game.min_players)
    }

    // The game won and has more than one deck: everyone picks the deck the same way
    fn start_deck_vote(&mut self, game_id: &'static str, me: &WeakSender<RoomCommand>) {
        self.open_vote(Some(game_id), me);
        tracing::info!("Deck vote for {game_id} started in room {}", self.code);
        // Still the voting phase, so only the new vote goes out
        self.broadcast(&self.vote_message());
    }

    // A fresh vote with its own number and time limit
    fn open_vote(&mut self, deck_for: Option<&'static str>, me: &WeakSender<RoomCommand>) {
        self.votes_started += 1;
        let number = self.votes_started;
        self.state = RoomState::Voting {
            votes: HashMap::new(),
            number,
            ends_at: Instant::now() + VOTE_DURATION,
            deck_for,
        };
        remind(me, VOTE_DURATION, RoomCommand::VoteTimeout { number });
    }

    // No need to wait out the timer once every connected player has picked
    pub(super) fn end_vote_if_everyone_voted(&mut self, me: &WeakSender<RoomCommand>) {
        let RoomState::Voting { votes, .. } = &self.state else {
            return;
        };
        let everyone_voted = self
            .players
            .iter()
            .filter(|player| player.disconnected_since.is_none())
            .all(|player| votes.contains_key(&player.id));
        if everyone_voted {
            self.end_vote(me);
        }
    }

    // Announce the winner, then pick its deck or start it. Nobody voting for a game goes back to
    // the lobby
    pub(super) fn end_vote(&mut self, me: &WeakSender<RoomCommand>) {
        let RoomState::Voting {
            votes, deck_for, ..
        } = std::mem::replace(&mut self.state, RoomState::Lobby)
        else {
            return;
        };
        let winner = pick_winner(&votes, &mut rand::rng());
        if let Some(game_id) = deck_for {
            self.end_deck_vote(game_id, winner, me);
            return;
        }

        let Some(winner) = winner else {
            tracing::info!("Nobody voted in room {}", self.code);
            self.return_to_lobby();
            return;
        };
        tracing::info!("{} won the vote in room {}", winner.choice, self.code);
        self.broadcast(&ServerMessage::VoteResult {
            game: winner.choice.to_string(),
            deck: None,
            tie_break: winner.tie_break,
        });
        let Some(info) = find_game(self.games, winner.choice) else {
            return;
        };
        if info.decks.len() > 1 {
            self.start_deck_vote(info.id, me);
        } else {
            self.start_game(info, info.decks.first().map(|deck| deck.id), me);
        }
    }

    // The deck that won starts the game. The game is already chosen, so if nobody picked a deck
    // it starts with the first one
    fn end_deck_vote(
        &mut self,
        game_id: &'static str,
        winner: Option<Winner>,
        me: &WeakSender<RoomCommand>,
    ) {
        let Some(info) = find_game(self.games, game_id) else {
            self.return_to_lobby();
            return;
        };
        let deck = winner
            .as_ref()
            .map(|winner| winner.choice)
            .or_else(|| info.decks.first().map(|deck| deck.id));
        tracing::info!("{game_id} with deck {deck:?} won in room {}", self.code);
        self.broadcast(&ServerMessage::VoteResult {
            game: game_id.to_string(),
            deck: deck.map(str::to_string),
            tie_break: winner.is_some_and(|winner| winner.tie_break),
        });
        self.start_game(info, deck, me);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    // Player 1 voted for the first game, player 2 for the second, and so on
    fn votes(games: &[&'static str]) -> HashMap<u32, &'static str> {
        (1..).zip(games.iter().copied()).collect()
    }

    fn rng(seed: u64) -> StdRng {
        StdRng::seed_from_u64(seed)
    }

    #[test]
    fn nobody_voted_means_no_winner() {
        assert_eq!(pick_winner(&votes(&[]), &mut rng(1)), None);
    }

    #[test]
    fn most_votes_wins() {
        let votes = votes(&["bad_takes", "trivia", "bad_takes"]);
        assert_eq!(
            pick_winner(&votes, &mut rng(1)),
            Some(Winner {
                choice: "bad_takes",
                tie_break: false,
            })
        );
    }

    #[test]
    fn a_single_vote_wins() {
        let winner = pick_winner(&votes(&["trivia"]), &mut rng(1)).unwrap();
        assert_eq!(winner.choice, "trivia");
        assert!(!winner.tie_break);
    }

    #[test]
    fn tie_is_broken_and_says_so() {
        let votes = votes(&["bad_takes", "trivia", "drawing", "drawing", "bad_takes"]);
        let winner = pick_winner(&votes, &mut rng(1)).unwrap();

        assert!(["bad_takes", "drawing"].contains(&winner.choice));
        assert!(winner.tie_break);
    }

    #[test]
    fn same_seed_picks_the_same_game() {
        let votes = votes(&["bad_takes", "trivia"]);
        let first = pick_winner(&votes, &mut rng(42));
        let second = pick_winner(&votes, &mut rng(42));
        assert_eq!(first, second);
    }

    #[test]
    fn tie_break_is_fair() {
        let votes = votes(&["bad_takes", "trivia"]);
        let mut rng = rng(7);
        let rounds = 1000;
        let bad_takes_wins = (0..rounds)
            .filter(|_| pick_winner(&votes, &mut rng).unwrap().choice == "bad_takes")
            .count();

        // Each should win about half the time
        assert!(
            (400..=600).contains(&bad_takes_wins),
            "bad_takes won {bad_takes_wins} of {rounds}"
        );
    }
}
