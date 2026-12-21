// Dealing the cards: the hole cards so far
use super::DeadMansHand;
use crate::games::PlayerId;
use crate::games::cards::{Card, Deck};

impl DeadMansHand {
    // A fresh shuffle, then two cards each. One at a time round the table, starting after the
    // button, the way a dealer does it
    pub(super) fn deal_hole_cards(&mut self) {
        self.deck = Deck::shuffled(&mut self.rng);
        let seats = self.table.seats().len();
        let players: Vec<PlayerId> = (1..=seats)
            .filter_map(|steps| self.table.seat_after_button(steps))
            .map(|seat| seat.player)
            .collect();
        let mut deal_round = || -> Vec<Card> {
            players
                .iter()
                .map(|_| self.deck.deal().expect("enough cards for 10 players"))
                .collect()
        };
        let (first, second) = (deal_round(), deal_round());
        self.hole_cards = players
            .iter()
            .zip(first.into_iter().zip(second))
            .map(|(&player, (one, two))| (player, [one, two]))
            .collect();
    }
}
