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

// How strong five cards are. Hands compare by their kind first, then by the ranks that break
// a tie, most important first
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hand {
    pub rank: HandRank,
    pub tie_breakers: Vec<Rank>,
}

impl Hand {
    // The highest straight flush, ace high
    pub fn is_royal_flush(&self) -> bool {
        self.rank == HandRank::StraightFlush && self.tie_breakers[0] == Rank::Ace
    }

    // What the phones call it, like "Full house"
    pub fn name(&self) -> &'static str {
        if self.is_royal_flush() {
            return "Royal flush";
        }
        match self.rank {
            HandRank::HighCard => "High card",
            HandRank::OnePair => "One pair",
            HandRank::TwoPair => "Two pair",
            HandRank::ThreeOfAKind => "Three of a kind",
            HandRank::Straight => "Straight",
            HandRank::Flush => "Flush",
            HandRank::FullHouse => "Full house",
            HandRank::FourOfAKind => "Four of a kind",
            HandRank::StraightFlush => "Straight flush",
        }
    }

    // The line under the name: "Ace high", "Jacks", "Aces and eights", "Kings over sevens".
    // A royal flush needs none
    pub fn detail(&self) -> Option<String> {
        if self.is_royal_flush() {
            return None;
        }
        let ranks = &self.tie_breakers;
        let detail = match self.rank {
            HandRank::HighCard | HandRank::Straight | HandRank::Flush | HandRank::StraightFlush => {
                format!("{} high", ranks[0].name())
            }
            HandRank::OnePair | HandRank::ThreeOfAKind | HandRank::FourOfAKind => ranks[0].plural(),
            HandRank::TwoPair => format!("{} and {}", ranks[0].plural(), ranks[1].plural()),
            HandRank::FullHouse => format!("{} over {}", ranks[0].plural(), ranks[1].plural()),
        };
        // Sentence case: only the first letter is a capital
        let mut letters = detail.chars();
        letters
            .next()
            .map(|first| first.to_uppercase().chain(letters).collect())
    }
}

// How strong these five cards are, to compare with another hand
pub fn evaluate(cards: &[Card; 5]) -> Hand {
    let rank = rank(cards);
    let tie_breakers = match rank {
        // Only the top card counts
        HandRank::Straight | HandRank::StraightFlush => vec![straight_top(cards)],
        // Biggest group first, then the highest. Kings over sevens are [K, 7]; a flush or
        // high card is all five, highest first
        _ => groups(cards).into_iter().map(|(_, rank)| rank).collect(),
    };
    Hand { rank, tie_breakers }
}

// The best five out of a player's cards and the shared ones, and how strong they are
#[derive(Debug, Clone, PartialEq)]
pub struct Best {
    pub hand: Hand,
    pub cards: [Card; 5],
}

// The best five cards out of five to seven. None with fewer than five
pub fn best_of(cards: &[Card]) -> Option<Best> {
    // Every way to pick five: each bit of picks says whether that card is in
    (0u32..1 << cards.len())
        .filter(|picks| picks.count_ones() == 5)
        .map(|picks| {
            let five: Vec<Card> = (0..cards.len())
                .filter(|i| picks & (1 << i) != 0)
                .map(|i| cards[i])
                .collect();
            let five: [Card; 5] = five.try_into().expect("five cards");
            Best {
                hand: evaluate(&five),
                cards: five,
            }
        })
        .max_by(|a, b| a.hand.cmp(&b.hand))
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

// Each rank in the hand with how many cards have it, biggest group first, then the higher rank
fn groups(cards: &[Card; 5]) -> Vec<(usize, Rank)> {
    let mut groups: Vec<(usize, Rank)> = Rank::ALL
        .iter()
        .map(|&rank| (cards.iter().filter(|card| card.rank == rank).count(), rank))
        .filter(|&(size, _)| size > 0)
        .collect();
    groups.sort_unstable_by(|a, b| b.cmp(a));
    groups
}

// How many cards share each rank, biggest group first. Two kings, two sevens and an ace
// are [2, 2, 1]
fn group_sizes(cards: &[Card; 5]) -> Vec<usize> {
    groups(cards).into_iter().map(|(size, _)| size).collect()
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

// A straight's top card. With the ace low it's the five, so A 2 3 4 5 is the lowest straight
fn straight_top(cards: &[Card; 5]) -> Rank {
    let mut values = cards.map(|card| card.rank.value());
    values.sort_unstable();
    if values == ACE_LOW {
        return Rank::Five;
    }
    cards
        .iter()
        .map(|card| card.rank)
        .max()
        .expect("five cards")
}
