// Giving chips to another player
use super::DeadMansHand;
use super::ledger::Reason;
use super::state::Chips;
use crate::games::{GameError, PlayerId};

// A gift made during a hand, waiting for it to end
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldGift {
    pub from: PlayerId,
    pub to: PlayerId,
    pub chips: Chips,
}

impl DeadMansHand {
    // One seated player gives another some of their chips, broke players included. Between
    // hands it goes through at once. During a hand it's held until the hand ends, since chips
    // being played for can't be given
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
            self.held_gifts.push(HeldGift {
                from: giver,
                to,
                chips,
            });
            return Ok(());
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

    // The hand is over: held gifts go through in the order they were made, from the giver's
    // stack as it is now
    pub(super) fn send_held_gifts(&mut self) {
        for gift in std::mem::take(&mut self.held_gifts) {
            if gift.chips > self.stack_of(gift.from) {
                continue;
            }
            self.table
                .move_chips(
                    Reason::Gift {
                        from: gift.from,
                        to: gift.to,
                    },
                    gift.chips,
                )
                .expect("both are seated and the giver has the chips");
        }
    }
}
