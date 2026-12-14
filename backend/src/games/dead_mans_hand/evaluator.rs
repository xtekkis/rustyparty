// Works out what a hand is and which hand wins

use crate::games::cards::{Card, Rank};

// The kinds of hand, lowest first, so a better hand compares greater.
// A royal flush is the highest straight flush, not a kind of its own
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HandRank {
    HighCard,
    OnePair,
    TwoPair,
    ThreeOfAKind,
    Straight,
    Flush,
    FullHouse,
    FourOfAKind,
    StraightFlush,
}

// What these five cards are
pub fn rank(cards: &[Card; 5]) -> HandRank {
    match group_sizes(cards)[..] {
        [4, 1] => HandRank::FourOfAKind,
        [3, 1, 1] => HandRank::ThreeOfAKind,
        [2, 2, 1] => HandRank::TwoPair,
        [2, 1, 1, 1] => HandRank::OnePair,
        // Five different ranks from here on
        _ if is_flush(cards) => HandRank::Flush,
        _ if is_straight(cards) => HandRank::Straight,
        _ => HandRank::HighCard,
    }
}

// How many cards share each rank, biggest group first. Two kings, two sevens and an ace
// are [2, 2, 1]
fn group_sizes(cards: &[Card; 5]) -> Vec<usize> {
    let mut sizes: Vec<usize> = Rank::ALL
        .iter()
        .map(|&rank| cards.iter().filter(|card| card.rank == rank).count())
        .filter(|&size| size > 0)
        .collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes
}

// All five of one suit
fn is_flush(cards: &[Card; 5]) -> bool {
    cards.iter().all(|card| card.suit == cards[0].suit)
}

// Five ranks in a row, in whatever order the cards come
fn is_straight(cards: &[Card; 5]) -> bool {
    let mut values = cards.map(|card| card.rank.value());
    values.sort_unstable();
    values.windows(2).all(|pair| pair[1] == pair[0] + 1)
}
