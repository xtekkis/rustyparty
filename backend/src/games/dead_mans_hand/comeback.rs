// Coming back from the dead: the side bet, and the table average comebacks and late joiners
// are sized from. And late joiners taking a seat
use super::ledger::Reason;
use super::state::Chips;
use super::{DeadMansHand, MAX_PLAYERS};
use crate::games::{GameError, PlayerId};

// A dead player rising again, for the announcement
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comeback {
    pub player: PlayerId,
    // Whether their pick won the hand or a share of it. None when everyone broke came back at
    // once, with no side bet
    pub called_it: Option<bool>,
    pub chips: Chips,
}

impl DeadMansHand {
    // When a hand ends, each dead player who picked comes back: with 75% of the table average
    // if their pick won the hand or a share of it, and 50% if not. Players who haven't picked
    // stay dead
    pub(super) fn settle_side_bets(&mut self) {
        let average = self.table_average();
        let mut bets: Vec<(PlayerId, PlayerId)> = self.side_bets.drain().collect();
        bets.sort_unstable();
        for (player, pick) in bets {
            let called_it = self.pot_winners.contains(&pick);
            let percent = if called_it { 75 } else { 50 };
            let chips = average * percent / 100;
            self.table
                .move_chips(Reason::Comeback { to: player }, chips)
                .expect("a dead player still has a seat");
            self.comebacks.push(Comeback {
                player,
                called_it: Some(called_it),
                chips,
            });
        }
    }

    // A dead player picks who wins the hand they're sitting out. Once, before or during it
    pub(super) fn side_bet(&mut self, player: PlayerId, pick: PlayerId) -> Result<(), GameError> {
        if !self.dead.contains(&player) {
            return Err(GameError {
                code: "not_dead",
                message: "Only a player who went broke makes the side bet",
            });
        }
        if self.side_bets.contains_key(&player) {
            return Err(GameError {
                code: "already_bet",
                message: "You already picked",
            });
        }
        // During the hand, someone holding cards. Before it, someone who'll be dealt in
        let in_the_hand = if self.hand_running {
            self.hole_cards.contains_key(&pick)
        } else {
            self.table.seats().iter().any(|seat| seat.player == pick) && self.dealt_in(pick)
        };
        if !in_the_hand {
            return Err(GameError {
                code: "not_in_the_hand",
                message: "Pick a player in this hand",
            });
        }
        self.side_bets.insert(player, pick);
        Ok(())
    }

    // With fewer than two players holding chips there's no hand to bet on, so everyone broke
    // comes back at once with 75% of the table average, and no side bet
    pub(super) fn bring_everyone_back_if_stuck(&mut self) {
        let seats = self.table.seats().iter();
        let with_chips = seats.filter(|seat| seat.stack() > 0).count();
        if with_chips >= 2 || self.dead.is_empty() {
            return;
        }
        let average = self.table_average();
        let mut dead: Vec<PlayerId> = self.dead.drain().collect();
        dead.sort_unstable();
        self.side_bets.clear();
        for player in dead {
            let chips = average * 75 / 100;
            self.table
                .move_chips(Reason::Comeback { to: player }, chips)
                .expect("a dead player still has a seat");
            self.comebacks.push(Comeback {
                player,
                called_it: None,
                chips,
            });
        }
    }

    // A watcher taps Join table. They're seated when the next hand starts
    pub(super) fn join_table(&mut self, player: PlayerId) -> Result<(), GameError> {
        if !self.watching.contains(&player) {
            return Err(GameError {
                code: "not_watching",
                message: "You already have a seat",
            });
        }
        if self.joining.contains(&player) {
            return Ok(());
        }
        if self.table.seats().len() + self.joining.len() >= MAX_PLAYERS {
            return Err(GameError {
                code: "table_full",
                message: "The table is full",
            });
        }
        self.joining.push(player);
        Ok(())
    }

    // Everyone who tapped Join table sits down, in the order they tapped, each with 75% of the
    // table average from before any of them sat
    pub(super) fn seat_joiners(&mut self) {
        if self.joining.is_empty() {
            return;
        }
        let chips = self.table_average() * 75 / 100;
        for player in std::mem::take(&mut self.joining) {
            self.watching.remove(&player);
            self.table.add_seat(player);
            self.table
                .move_chips(Reason::Join { to: player }, chips)
                .expect("they just sat down");
        }
    }

    // Every chip on the table, stacks and pot, shared between the seated players, broke ones
    // too. Rounded down to a whole number of big blinds
    pub(super) fn table_average(&self) -> Chips {
        let seats = self.table.seats();
        let Ok(seated) = Chips::try_from(seats.len()) else {
            return 0;
        };
        if seated == 0 {
            return 0;
        }
        let stacks: Chips = seats.iter().map(|seat| seat.stack()).sum();
        let average = (stacks + self.table.pot()) / seated;
        let big = self.blinds.big.max(1);
        average - average % big
    }
}
