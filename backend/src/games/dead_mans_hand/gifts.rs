// Giving chips to another player
use super::DeadMansHand;
use super::ledger::Reason;
use super::state::Chips;
use crate::games::{GameError, PlayerId};

impl DeadMansHand {
    // One seated player gives another some of their chips, broke players included. Between
    // hands it goes through at once
    pub(super) fn give(
        &mut self,
        giver: PlayerId,
        to: PlayerId,
        chips: Chips,
    ) -> Result<(), GameError> {
        let seated = |player| self.table.seats().iter().any(|seat| seat.player == player);
        if !seated(giver) {
            return Err(GameError {
                code: "not_seated",
                message: "Only players at the table can give chips",
            });
        }
        if to == giver || !seated(to) {
            return Err(GameError {
                code: "bad_gift",
                message: "Give chips to another player at the table",
            });
        }
        if chips == 0 || chips > self.stack_of(giver) {
            return Err(GameError {
                code: "not_enough_chips",
                message: "Give at least 1 chip, and no more than you have",
            });
        }
        if self.hand_running {
            return Err(GameError {
                code: "hand_running",
                message: "Chips can be given between hands",
            });
        }
        self.table
            .move_chips(Reason::Gift { from: giver, to }, chips)
            .expect("checked above");
        // Giving everything away is going broke
        if self.stack_of(giver) == 0 {
            self.dead.insert(giver);
            self.bring_everyone_back_if_stuck();
        }
        Ok(())
    }
}
