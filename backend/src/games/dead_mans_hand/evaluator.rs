// Works out what a hand is and which hand wins

use crate::games::cards::{Card, Rank};

// The lowest straight, with the ace below the two: 2 3 4 5 and the ace's 14
const ACE_LOW: [u8; 5] = [2, 3, 4, 5, 14];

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

// How strong five cards are. Hands compare by their kind first
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hand {
    pub rank: HandRank,
}

// How strong these five cards are, to compare with another hand
pub fn evaluate(cards: &[Card; 5]) -> Hand {
    Hand { rank: rank(cards) }
}

// What these five cards are
pub fn rank(cards: &[Card; 5]) -> HandRank {
    match group_sizes(cards)[..] {
        [4, 1] => HandRank::FourOfAKind,
        [3, 2] => HandRank::FullHouse,
        [3, 1, 1] => HandRank::ThreeOfAKind,
        [2, 2, 1] => HandRank::TwoPair,
        [2, 1, 1, 1] => HandRank::OnePair,
        // Five different ranks from here on
        _ if is_flush(cards) && is_straight(cards) => HandRank::StraightFlush,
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

// Five ranks in a row, in whatever order the cards come. The ace counts high or low
fn is_straight(cards: &[Card; 5]) -> bool {
    let mut values = cards.map(|card| card.rank.value());
    values.sort_unstable();
    values == ACE_LOW || values.windows(2).all(|pair| pair[1] == pair[0] + 1)
}
