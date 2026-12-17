// The hand hint: what one more shared card could give a player

use crate::games::cards::{Card, Deck};
use crate::games::dead_mans_hand::evaluator::{Hand, HandRank, best_of};

// The kinds of hand the hint looks for: a straight and up. A royal flush is the highest
// straight flush, and its name says so
const AIMED_AT: &[HandRank] = &[
    HandRank::StraightFlush,
    HandRank::FourOfAKind,
    HandRank::FullHouse,
    HandRank::Flush,
    HandRank::Straight,
];

// The hands one more shared card could give this player, best first, by name. Only after the
// flop and after the turn. Worked out from what they can see: every card that isn't in their
// hand or on the table. Never the real deck, which would give away other players' cards
pub fn aiming_for(hole: &[Card; 2], board: &[Card]) -> Vec<&'static str> {
    if !(3..=4).contains(&board.len()) {
        return Vec::new();
    }
    let seen: Vec<Card> = hole.iter().chain(board).copied().collect();
    let mut draws: Vec<Hand> = unseen(&seen)
        .filter_map(|card| {
            let mut cards = seen.clone();
            cards.push(card);
            let hand = best_of(&cards)?.hand;
            AIMED_AT.contains(&hand.rank).then_some(hand)
        })
        .collect();
    draws.sort_unstable_by(|a, b| b.cmp(a));
    let mut names: Vec<&'static str> = draws.iter().map(Hand::name).collect();
    names.dedup();
    names
}

// Every card this player can't see
fn unseen(seen: &[Card]) -> impl Iterator<Item = Card> {
    let mut deck = Deck::full();
    std::iter::from_fn(move || deck.deal()).filter(|card| !seen.contains(card))
}
