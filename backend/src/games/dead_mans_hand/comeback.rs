// Coming back from the dead: the side bet, and the table average comebacks are sized from
use super::DeadMansHand;
use super::state::Chips;
use crate::games::{GameError, PlayerId};

impl DeadMansHand {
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
