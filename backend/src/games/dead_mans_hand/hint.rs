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
// hand or on the table. Never the real deck, which would give away other players' cards.
// A draw only counts if it beats the hand they have, and if their own cards are part of it
pub fn aiming_for(hole: &[Card; 2], board: &[Card]) -> Vec<&'static str> {
    if !(3..=4).contains(&board.len()) {
        return Vec::new();
    }
    let seen: Vec<Card> = hole.iter().chain(board).copied().collect();
    let Some(current) = best_of(&seen).map(|best| best.hand) else {
        return Vec::new();
    };
    let mut draws: Vec<Hand> = unseen(&seen)
        .filter_map(|card| {
            let mut cards = seen.clone();
            cards.push(card);
            let hand = best_of(&cards)?.hand;
            // A better kind of hand than now. A higher straight when you have one isn't news
            let beats_yours = hand > current && hand.name() != current.name();
            // The shared cards and this one on their own, once that's five cards (after the
            // turn). If they're as good, the draw is everyone's, not yours
            let mut shared = board.to_vec();
            shared.push(card);
            let uses_yours = best_of(&shared).is_none_or(|everyones| hand > everyones.hand);
            (AIMED_AT.contains(&hand.rank) && beats_yours && uses_yours).then_some(hand)
        })
        .collect();
    draws.sort_unstable_by(|a, b| b.cmp(a));
    let mut names: Vec<&'static str> = draws.iter().map(Hand::name).collect();
    names.dedup();
    names
}

// The name of the best hand this player has now. Before the flop that's their two cards alone
pub fn have(hole: &[Card; 2], board: &[Card]) -> &'static str {
    let seen: Vec<Card> = hole.iter().chain(board).copied().collect();
    match best_of(&seen) {
        Some(best) => best.hand.name(),
        None if hole[0].rank == hole[1].rank => "One pair",
        None => "High card",
    }
}

// Every card this player can't see
fn unseen(seen: &[Card]) -> impl Iterator<Item = Card> {
    let mut deck = Deck::full();
    std::iter::from_fn(move || deck.deal()).filter(|card| !seen.contains(card))
}
