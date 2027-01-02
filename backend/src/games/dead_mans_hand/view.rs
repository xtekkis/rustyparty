// What each phone is told: the table everyone can see, and their own cards
use serde_json::{Value, json};

use super::DeadMansHand;
use super::hint::{aiming_for, have};
use super::pots::split_into_pots;
use super::settings::HandHint;
use super::state::Chips;
use crate::games::PlayerId;

impl DeadMansHand {
    // The table, and this player's own two cards. Nobody else's, unless they were shown
    pub(super) fn view_of(&self, player: PlayerId) -> Value {
        let mut view = self.table_view();
        view["your_cards"] = json!(self.hole_codes(player));
        view["hint"] = self.hint_for(player);
        view["your_side_bet"] = json!(self.side_bets.get(&player));
        view["watching"] = json!(self.watching.contains(&player));
        view["joining"] = json!(self.joining.contains(&player));
        view
    }

    // What this player has, and with the full hint what one more shared card could give them.
    // Nothing when the host turned the hint off, or for someone not in the hand
    fn hint_for(&self, player: PlayerId) -> Value {
        let Some(hole) = self.hole_cards.get(&player) else {
            return Value::Null;
        };
        if !self.still_in(player) {
            return Value::Null;
        }
        match self.hint {
            HandHint::Off => Value::Null,
            HandHint::Hand => json!({ "have": have(hole, &self.board) }),
            HandHint::HandAndAiming => json!({
                "have": have(hole, &self.board),
                "aiming_for": aiming_for(hole, &self.board),
            }),
        }
    }

    // A player's two cards as codes, if they were dealt in
    fn hole_codes(&self, player: PlayerId) -> Option<Vec<String>> {
        let hole = self.hole_cards.get(&player)?;
        Some(hole.iter().map(ToString::to_string).collect())
    }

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
                    // Face up at a showdown, or after an uncontested win if they chose to
                    "shown": self
                        .shown
                        .contains(&seat.player)
                        .then(|| self.hole_codes(seat.player))
                        .flatten(),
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
            "minutes_left": self.minutes_left(),
            "minutes_to_next_level": self.minutes_to_next_level(),
            "comebacks": self.comebacks.iter().map(|comeback| json!({
                "player": comeback.player,
                "called_it": comeback.called_it,
                "chips": comeback.chips,
            })).collect::<Vec<_>>(),
        })
    }

    // What a seat shows next to its stack
    // Dead is broke and sitting a hand out. Away covers sitting out, waiting for the next hand
    // and a dropped phone, as the kit draws them the same
    fn seat_state(&self, player: PlayerId) -> &'static str {
        let missing_this_hand = self.hand_running && !self.hole_cards.contains_key(&player);
        if self.dead.contains(&player) {
            "dead"
        } else if self.sitting_out.contains(&player) || missing_this_hand {
            "away"
        } else if self.folded.contains(&player) {
            "folded"
        } else if self.still_in(player) && self.stack_of(player) == 0 {
            "all_in"
        } else if self.away.contains(&player) {
            "away"
        } else {
            "in"
        }
    }

    // The main pot, then any side pots, from the betting rounds already over. This round's
    // bets are still in front of the seats. None once the pot has been paid out
    fn pots_in_the_middle(&self) -> Vec<Chips> {
        if self.table.pot() == 0 {
            return Vec::new();
        }
        split_into_pots(&self.contributions(true))
            .into_iter()
            .map(|pot| pot.chips)
            .collect()
    }
}
