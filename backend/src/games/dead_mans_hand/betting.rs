// Betting: the blinds so far
use super::DeadMansHand;
use super::ledger::Reason;
use super::state::Chips;

// The two bets that are paid before anyone sees their cards
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Blinds {
    pub small: Chips,
    pub big: Chips,
}

pub const FIRST_BLINDS: Blinds = Blinds { small: 10, big: 20 };

impl DeadMansHand {
    // The player after the button pays the small blind and the next one the big blind.
    // With two players the button pays the small one, as poker does heads-up.
    // Someone with fewer chips than that pays all they have
    pub(super) fn post_blinds(&mut self) {
        let small = if self.table.seats().len() == 2 { 0 } else { 1 };
        for (steps, blind) in [(small, self.blinds.small), (small + 1, self.blinds.big)] {
            let Some(seat) = self.table.seat_after_button(steps) else {
                return;
            };
            let (player, chips) = (seat.player, blind.min(seat.stack()));
            self.table
                .move_chips(Reason::Blind { from: player }, chips)
                .expect("never more than their stack");
        }
    }
}
