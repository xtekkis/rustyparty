// Betting: the blinds, whose turn it is and what they can do
use super::DeadMansHand;
use super::ledger::Reason;
use super::state::Chips;
use std::cmp::Reverse;
use std::collections::HashSet;

use crate::games::{GameError, PlayerId};

// The two bets that are paid before anyone sees their cards
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blinds {
    pub small: Chips,
    pub big: Chips,
}

pub const FIRST_BLINDS: Blinds = Blinds { small: 10, big: 20 };

impl DeadMansHand {
    // Where the small and big blind sit among the players dealt in, counted from the one after
    // the button: the next two, or with two players the button itself and then the other, as
    // poker does heads-up
    fn blind_places(&self, players: usize) -> (usize, usize) {
        if players == 2 { (1, 0) } else { (0, 1) }
    }

    // The small blind and then the big blind.
    // Someone with fewer chips than that pays all they have
    pub(super) fn post_blinds(&mut self) {
        self.start_betting_round();
        let players = self.players_from_the_button();
        let (small, big) = self.blind_places(players.len());
        for (place, blind) in [(small, self.blinds.small), (big, self.blinds.big)] {
            let Some(&player) = players.get(place) else {
                return;
            };
            let chips = blind.min(self.stack_of(player));
            self.put_in(player, chips, true);
        }
        // The full big blind, even when the player in it was short
        self.bet_to_match = self.blinds.big;
    }

    // Nobody has bet or acted yet. The smallest bet is the big blind
    pub(super) fn start_betting_round(&mut self) {
        self.round_bets.clear();
        self.acted.clear();
        self.bet_to_match = 0;
        self.min_raise = self.blinds.big;
    }

    // Chips from a player into the pot, as a blind or a bet, counted as theirs this round
    fn put_in(&mut self, player: PlayerId, chips: Chips, blind: bool) {
        let reason = if blind {
            Reason::Blind { from: player }
        } else {
            Reason::Bet { from: player }
        };
        self.table
            .move_chips(reason, chips)
            .expect("never more than their stack");
        *self.round_bets.entry(player).or_default() += chips;
        *self.hand_bets.entry(player).or_default() += chips;
    }

    // What this player has bet this betting round
    pub(super) fn bet_of(&self, player: PlayerId) -> Chips {
        self.round_bets.get(&player).copied().unwrap_or_default()
    }

    // Before the flop the player after the big blind goes first. Heads-up that's the button.
    // Anyone whose blind took every chip they had is skipped, and if that's everyone, the cards
    // run out
    pub(super) fn first_turn_before_the_flop(&mut self) {
        let players = self.players_from_the_button();
        let (_, big) = self.blind_places(players.len());
        let count = players.len();
        let first = (1..=count)
            .map(|steps| players[(big + steps) % count])
            .find(|&player| self.needs_to_act(player));
        self.set_turn(first);
        if first.is_none() && count >= 2 {
            self.next_cards();
        }
    }

    // After the flop, and after the turn and the river, the first player still in after the
    // button goes first. Heads-up that's the big blind, so the button acts last
    pub(super) fn first_turn_after_the_flop(&mut self) {
        let seats = self.table.seats().len();
        let mut after_button = (1..=seats)
            .filter_map(|steps| self.table.seat_after_button(steps))
            .map(|seat| seat.player);
        let first = after_button.find(|&player| self.needs_to_act(player));
        self.set_turn(first);
    }

    // Giving up the hand and any chips already in the pot
    pub(super) fn fold(&mut self, player: PlayerId) -> Result<(), GameError> {
        self.check_turn(player)?;
        self.folded.insert(player);
        self.acted.insert(player);
        self.pass_turn();
        Ok(())
    }

    // Passing without betting, only when there's nothing more to put in
    pub(super) fn check(&mut self, player: PlayerId) -> Result<(), GameError> {
        self.check_turn(player)?;
        if self.bet_of(player) < self.bet_to_match {
            return Err(GameError {
                code: "cannot_check",
                message: "There's a bet to call",
            });
        }
        self.acted.insert(player);
        self.pass_turn();
        Ok(())
    }

    // Putting in enough to match the bet, or everything left if that's less
    pub(super) fn call(&mut self, player: PlayerId) -> Result<(), GameError> {
        self.check_turn(player)?;
        let owed = self.bet_to_match.saturating_sub(self.bet_of(player));
        if owed == 0 {
            return Err(GameError {
                code: "nothing_to_call",
                message: "There's no bet to call, you can check",
            });
        }
        let chips = owed.min(self.stack_of(player));
        self.put_in(player, chips, false);
        self.acted.insert(player);
        self.pass_turn();
        Ok(())
    }

    // Making everyone put in more: `to` is the player's whole bet this round once it's done.
    // It goes up by at least the last raise this round, and never less than the big blind
    pub(super) fn raise(&mut self, player: PlayerId, to: Chips) -> Result<(), GameError> {
        self.check_turn(player)?;
        self.check_may_raise(player)?;
        if to < self.bet_to_match + self.min_raise {
            return Err(GameError {
                code: "raise_too_small",
                message: "A raise has to be at least as big as the last one",
            });
        }
        let chips = to - self.bet_of(player);
        if chips > self.stack_of(player) {
            return Err(GameError {
                code: "not_enough_chips",
                message: "You don't have that many chips",
            });
        }
        self.put_in(player, chips, false);
        self.min_raise = to - self.bet_to_match;
        self.bet_to_match = to;
        // A full raise opens the betting again for everyone else
        self.acted = HashSet::from([player]);
        self.pass_turn();
        Ok(())
    }

    // Putting in every chip left. When that's more than the bet to match it's a raise, and a
    // full-sized one sets the next minimum raise
    pub(super) fn all_in(&mut self, player: PlayerId) -> Result<(), GameError> {
        self.check_turn(player)?;
        let chips = self.stack_of(player);
        if chips == 0 {
            return Err(GameError {
                code: "no_chips",
                message: "You have no chips left to bet",
            });
        }
        let total = self.bet_of(player) + chips;
        if total > self.bet_to_match {
            self.check_may_raise(player)?;
        }
        self.put_in(player, chips, false);
        self.acted.insert(player);
        if total > self.bet_to_match {
            let raised_by = total - self.bet_to_match;
            // Only a full raise opens the betting again. A short one just has to be called
            if raised_by >= self.min_raise {
                self.min_raise = raised_by;
                self.acted = HashSet::from([player]);
            }
            self.bet_to_match = total;
        }
        self.pass_turn();
        Ok(())
    }

    // Everyone else folded: the last player in takes the whole pot, without showing their cards
    fn win_uncontested(&mut self) {
        self.return_uncalled_bet();
        let mut seats = self.table.seats().iter();
        let Some(winner) = seats.find(|seat| self.still_in(seat.player)) else {
            return;
        };
        let (winner, pot) = (winner.player, self.table.pot());
        self.table
            .move_chips(Reason::Win { to: winner }, pot)
            .expect("the pot holds exactly the pot");
        self.uncontested_winner = Some(winner);
        self.pot_winners.insert(winner);
        self.round_bets.clear();
        self.end_hand();
    }

    // Once the betting is over, the part of the biggest bet nobody else matched goes back to
    // whoever made it. It was never won, so it's a refund, and no pot includes it
    pub(super) fn return_uncalled_bet(&mut self) {
        let mut bets: Vec<(PlayerId, Chips)> = self
            .hand_bets
            .iter()
            .map(|(&player, &chips)| (player, chips))
            .collect();
        // Biggest first
        bets.sort_unstable_by_key(|&(_, chips)| Reverse(chips));
        let (Some(&(player, biggest)), next) = (bets.first(), bets.get(1)) else {
            return;
        };
        let uncalled = biggest - next.map_or(0, |&(_, chips)| chips);
        // A player who folded by leaving left it behind
        if uncalled == 0 || !self.still_in(player) {
            return;
        }
        self.table
            .move_chips(Reason::Refund { to: player }, uncalled)
            .expect("their bet is in the pot");
        self.hand_bets.insert(player, biggest - uncalled);
        // It was bet in the last round, so it comes off that round's bet too
        let round_bet = self.bet_of(player).saturating_sub(uncalled);
        self.round_bets.insert(player, round_bet);
    }

    // The winner of an uncontested pot turning their cards face up, if they want to. Only
    // until the next hand. Showing twice is the same as once
    pub(super) fn show(&mut self, player: PlayerId) -> Result<(), GameError> {
        if self.uncontested_winner != Some(player) {
            return Err(GameError {
                code: "cannot_show",
                message: "Only a winner nobody called can show their cards",
            });
        }
        self.shown.insert(player);
        Ok(())
    }

    // Whether this player can put in more than the bet. Not if they've acted since the last
    // full raise, so a short all-in only lets them call or fold. And not when nobody else
    // could answer it, because everyone else is all in
    pub(super) fn may_raise(&self, player: PlayerId) -> bool {
        let answerable = self
            .table
            .clockwise_after(player)
            .into_iter()
            .any(|other| other != player && self.can_act(other));
        !self.acted.contains(&player) && answerable
    }

    fn check_may_raise(&self, player: PlayerId) -> Result<(), GameError> {
        if self.may_raise(player) {
            Ok(())
        } else {
            Err(GameError {
                code: "cannot_raise",
                message: "You can only call or fold right now",
            })
        }
    }

    pub(super) fn stack_of(&self, player: PlayerId) -> Chips {
        let mut seats = self.table.seats().iter();
        seats
            .find(|seat| seat.player == player)
            .map_or(0, |seat| seat.stack())
    }

    // A player who's gone folds on the spot, whoever's turn it is. If that leaves one player in,
    // they win
    pub(super) fn fold_out(&mut self, player: PlayerId) {
        if self.turn == Some(player) {
            if let Err(error) = self.fold(player) {
                tracing::warn!("A player leaving couldn't fold: {}", error.code);
            }
        } else if self.still_in(player) {
            self.folded.insert(player);
            let seats = self.table.seats().iter();
            if seats.filter(|seat| self.still_in(seat.player)).count() < 2 {
                self.set_turn(None);
                self.win_uncontested();
            }
        }
    }

    fn check_turn(&self, player: PlayerId) -> Result<(), GameError> {
        if self.turn == Some(player) {
            Ok(())
        } else {
            Err(GameError {
                code: "not_your_turn",
                message: "It isn't your turn",
            })
        }
    }

    // Dealt in this hand and hasn't folded
    pub(super) fn still_in(&self, player: PlayerId) -> bool {
        self.hole_cards.contains_key(&player) && !self.folded.contains(&player)
    }

    // Still in and has chips left to bet with. Someone all in waits for the cards
    pub(super) fn can_act(&self, player: PlayerId) -> bool {
        self.still_in(player) && self.stack_of(player) > 0
    }

    // Someone who can still act and hasn't had their say since the betting opened, or owes
    // chips since then
    fn needs_to_act(&self, player: PlayerId) -> bool {
        self.can_act(player)
            && (!self.acted.contains(&player) || self.bet_of(player) < self.bet_to_match)
    }

    // The betting round is over once nobody needs to act: everyone with chips has matched the
    // bet and had their say. Players all in or folded are done already
    // Whose turn it is now. Each turn is counted, so its timer can be told apart from older ones
    fn set_turn(&mut self, turn: Option<PlayerId>) {
        self.turn = turn;
        self.turn_number = self.turn_number.wrapping_add(1);
    }

    pub(super) fn round_is_over(&self) -> bool {
        let mut seats = self.table.seats().iter();
        !seats.any(|seat| self.needs_to_act(seat.player))
    }

    // To the next player clockwise who needs to act. Nobody acts once everyone else has
    // folded, since the hand is over. Once the betting round is, the next cards come out
    pub(super) fn pass_turn(&mut self) {
        let Some(current) = self.turn else {
            return;
        };
        let seats = self.table.seats().iter();
        let players_in = seats.filter(|seat| self.still_in(seat.player)).count();
        if players_in < 2 {
            self.set_turn(None);
            self.win_uncontested();
        } else if self.round_is_over() {
            self.set_turn(None);
            self.next_cards();
        } else {
            let mut others = self.table.clockwise_after(current).into_iter();
            let next = others.find(|&player| self.needs_to_act(player));
            self.set_turn(next);
        }
    }
}
