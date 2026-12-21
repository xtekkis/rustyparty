// Betting: the blinds and whose turn it is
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
    // How many seats after the button the small blind is: the next one, or with two players
    // the button itself, as poker does heads-up
    fn small_blind_steps(&self) -> usize {
        if self.table.seats().len() == 2 { 0 } else { 1 }
    }

    // The small blind and then the big blind, in the next seat.
    // Someone with fewer chips than that pays all they have
    pub(super) fn post_blinds(&mut self) {
        let small = self.small_blind_steps();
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

    // Before the flop the player after the big blind goes first. Heads-up that's the button
    pub(super) fn first_turn_before_the_flop(&mut self) {
        let after_big_blind = self.small_blind_steps() + 2;
        self.turn = self
            .table
            .seat_after_button(after_big_blind)
            .map(|seat| seat.player);
    }
}
