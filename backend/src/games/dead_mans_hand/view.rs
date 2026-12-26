// What each phone is told: the table everyone can see
use serde_json::{Value, json};

use super::DeadMansHand;
use super::pots::{Contribution, split_into_pots};
use super::state::Chips;
use crate::games::PlayerId;

impl DeadMansHand {
    // The table as everyone sees it. Seats go clockwise in the order players sat down
    pub(super) fn table_view(&self) -> Value {
        let seats: Vec<Value> = self
            .table
            .seats()
            .iter()
            .map(|seat| {
                json!({
                    "player": seat.player,
                    "stack": seat.stack(),
                    "state": self.seat_state(seat.player),
                    "bet": self.bet_of(seat.player),
                })
            })
            .collect();
        json!({
            "seats": seats,
            "button": self.table.button(),
            "turn": self.turn,
            "board": self.board.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "pots": self.pots_in_the_middle(),
            "bet_to_match": self.bet_to_match,
            "min_raise": self.min_raise,
            "blinds": { "small": self.blinds.small, "big": self.blinds.big },
        })
    }

    // What a seat shows next to its stack
    fn seat_state(&self, player: PlayerId) -> &'static str {
        if self.folded.contains(&player) {
            "folded"
        } else if self.still_in(player) && self.stack_of(player) == 0 {
            "all_in"
        } else {
            "in"
        }
    }

    // The main pot, then any side pots, from the betting rounds already over. This round's
    // bets are still in front of the seats
    fn pots_in_the_middle(&self) -> Vec<Chips> {
        let Some(button) = self.table.button() else {
            return Vec::new();
        };
        let contributions: Vec<Contribution> = self
            .table
            .clockwise_after(button)
            .into_iter()
            .map(|player| Contribution {
                player,
                chips: self.hand_bets.get(&player).copied().unwrap_or_default()
                    - self.bet_of(player),
                still_in: self.still_in(player),
            })
            .collect();
        split_into_pots(&contributions)
            .into_iter()
            .map(|pot| pot.chips)
            .collect()
    }
}
