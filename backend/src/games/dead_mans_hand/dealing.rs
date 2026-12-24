// Dealing the cards: the hole cards, then the shared ones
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

    // After a betting round, the shared cards for the next one: the flop's three, then the
    // turn, then the river. With fewer than two players able to bet, nobody acts on them, so
    // the next cards come out straight away
    pub(super) fn next_cards(&mut self) {
        loop {
            match self.board.len() {
                0 => self.deal_to_board(3),
                3 | 4 => self.deal_to_board(1),
                // The river is out, the hands still in are shown next
                _ => return,
            }
            self.start_betting_round();
            let seats = self.table.seats().iter();
            if seats.filter(|seat| self.can_act(seat.player)).count() >= 2 {
                self.first_turn_after_the_flop();
                return;
            }
        }
    }

    // Shared cards everyone can use, face up in the middle
    fn deal_to_board(&mut self, cards: usize) {
        for _ in 0..cards {
            let card = self.deck.deal().expect("enough cards for the board");
            self.board.push(card);
        }
    }
}
