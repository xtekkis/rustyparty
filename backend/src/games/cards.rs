// A standard deck's ranks and suits, shared by every game played with playing cards

use std::fmt;
use std::str::FromStr;

use rand::rngs::{StdRng, SysRng};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use serde::{Serialize, Serializer};

// From two up to ace. Ordered, so a higher rank compares greater
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Rank {
    Two = 2,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    Ten,
    Jack,
    Queen,
    King,
    Ace,
}

impl Rank {
    // Every rank, lowest first
    pub const ALL: [Rank; 13] = [
        Rank::Two,
        Rank::Three,
        Rank::Four,
        Rank::Five,
        Rank::Six,
        Rank::Seven,
        Rank::Eight,
        Rank::Nine,
        Rank::Ten,
        Rank::Jack,
        Rank::Queen,
        Rank::King,
        Rank::Ace,
    ];

    // 2 to 10, then 11 for a jack up to 14 for an ace
    pub fn value(self) -> u8 {
        self as u8
    }

    // In words: "two" up to "ace"
    pub fn name(self) -> &'static str {
        match self {
            Rank::Two => "two",
            Rank::Three => "three",
            Rank::Four => "four",
            Rank::Five => "five",
            Rank::Six => "six",
            Rank::Seven => "seven",
            Rank::Eight => "eight",
            Rank::Nine => "nine",
            Rank::Ten => "ten",
            Rank::Jack => "jack",
            Rank::Queen => "queen",
            Rank::King => "king",
            Rank::Ace => "ace",
        }
    }

    // More than one: "kings", "sixes"
    pub fn plural(self) -> String {
        match self {
            Rank::Six => "sixes".to_string(),
            rank => format!("{}s", rank.name()),
        }
    }

    // How the phones write it: 2 to 10, then J, Q, K and A
    fn code(self) -> &'static str {
        match self {
            Rank::Two => "2",
            Rank::Three => "3",
            Rank::Four => "4",
            Rank::Five => "5",
            Rank::Six => "6",
            Rank::Seven => "7",
            Rank::Eight => "8",
            Rank::Nine => "9",
            Rank::Ten => "10",
            Rank::Jack => "J",
            Rank::Queen => "Q",
            Rank::King => "K",
            Rank::Ace => "A",
        }
    }
}

// No suit beats another in poker, so suits aren't ordered
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

impl Suit {
    pub const ALL: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

    // How the phones write it: s, h, d or c
    fn code(self) -> char {
        match self {
            Suit::Spades => 's',
            Suit::Hearts => 'h',
            Suit::Diamonds => 'd',
            Suit::Clubs => 'c',
        }
    }
}

// One card. Written the way the phones draw it, rank then suit: "As", "10h", "7c"
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Card {
    pub rank: Rank,
    pub suit: Suit,
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}{}", self.rank.code(), self.suit.code())
    }
}

// Sent to the phones as its code
impl Serialize for Card {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

// A code that isn't a card, like "1s" or "Ax"
#[derive(Debug, PartialEq)]
pub struct NotACard;

impl FromStr for Card {
    type Err = NotACard;

    // The suit is the last letter, the rank everything before it
    fn from_str(code: &str) -> Result<Card, NotACard> {
        let mut letters = code.chars();
        let suit_letter = letters.next_back().ok_or(NotACard)?;
        let rank_code = letters.as_str();
        let suit = Suit::ALL
            .into_iter()
            .find(|suit| suit.code() == suit_letter)
            .ok_or(NotACard)?;
        let rank = Rank::ALL
            .into_iter()
            .find(|rank| rank.code() == rank_code)
            .ok_or(NotACard)?;
        Ok(Card { rank, suit })
    }
}

// What real games shuffle with. Its seed comes straight from the operating system, so nobody
// can work out the cards, and it's long enough to reach every order of a deck
pub fn shuffling_rng() -> StdRng {
    StdRng::try_from_rng(&mut SysRng).expect("the operating system gives random numbers")
}

// The cards still to be dealt. The last one is the top of the deck
pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    // All 52 cards in order, suit by suit, two up to ace
    pub fn full() -> Deck {
        let cards = Suit::ALL
            .into_iter()
            .flat_map(|suit| Rank::ALL.into_iter().map(move |rank| Card { rank, suit }))
            .collect();
        Deck { cards }
    }

    // All 52 in a random order. Tests pass a seeded rng, so they get the same order every run
    pub fn shuffled(rng: &mut impl Rng) -> Deck {
        let mut deck = Deck::full();
        deck.cards.shuffle(rng);
        deck
    }

    // The top card, none once every card is dealt
    pub fn deal(&mut self) -> Option<Card> {
        self.cards.pop()
    }

    // How many cards are left
    pub fn len(&self) -> usize {
        self.cards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cards.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    // Every card in the order it would be dealt
    fn deal_all(mut deck: Deck) -> Vec<Card> {
        std::iter::from_fn(|| deck.deal()).collect()
    }

    #[test]
    fn ranks_go_from_two_to_ace() {
        let values: Vec<u8> = Rank::ALL.iter().map(|rank| rank.value()).collect();
        assert_eq!(values, (2..=14).collect::<Vec<u8>>());
        assert!(Rank::Ace > Rank::King);
        assert!(Rank::Ten > Rank::Nine);
        assert!(Rank::Two < Rank::Three);
    }

    #[test]
    fn there_are_four_different_suits() {
        let suits: std::collections::HashSet<Suit> = Suit::ALL.into_iter().collect();
        assert_eq!(suits.len(), 4);
    }

    #[test]
    fn cards_are_written_as_the_phones_draw_them() {
        let card = |rank, suit| Card { rank, suit };
        assert_eq!(card(Rank::Ace, Suit::Spades).to_string(), "As");
        assert_eq!(card(Rank::Ten, Suit::Hearts).to_string(), "10h");
        assert_eq!(card(Rank::Seven, Suit::Clubs).to_string(), "7c");
        assert_eq!(
            serde_json::to_value(card(Rank::King, Suit::Diamonds)).unwrap(),
            serde_json::json!("Kd")
        );
    }

    #[test]
    fn every_card_reads_back_from_its_code() {
        for rank in Rank::ALL {
            for suit in Suit::ALL {
                let card = Card { rank, suit };
                assert_eq!(card.to_string().parse(), Ok(card));
            }
        }
    }

    #[test]
    fn codes_that_arent_cards_are_refused() {
        for code in ["", "s", "1s", "11h", "Ax", "as", "10", "A s", "Ass"] {
            assert_eq!(code.parse::<Card>(), Err(NotACard), "{code:?}");
        }
    }

    #[test]
    fn a_full_deck_deals_52_cards_then_none() {
        let mut deck = Deck::full();
        assert_eq!(deck.len(), 52);
        for left in (0..52).rev() {
            assert!(deck.deal().is_some());
            assert_eq!(deck.len(), left);
        }
        assert!(deck.is_empty());
        assert_eq!(deck.deal(), None);
    }

    #[test]
    fn the_same_seed_shuffles_the_same_way() {
        let first = deal_all(Deck::shuffled(&mut StdRng::seed_from_u64(7)));
        let again = deal_all(Deck::shuffled(&mut StdRng::seed_from_u64(7)));
        let other = deal_all(Deck::shuffled(&mut StdRng::seed_from_u64(8)));
        assert_eq!(first, again);
        assert_ne!(first, other);
        assert_ne!(first, deal_all(Deck::full()), "shuffled, not in order");
        assert_eq!(first.len(), 52);
    }

    #[test]
    fn real_games_never_start_from_the_same_seed() {
        let one = deal_all(Deck::shuffled(&mut shuffling_rng()));
        let other = deal_all(Deck::shuffled(&mut shuffling_rng()));
        assert_ne!(one, other);
    }

    #[test]
    fn every_deck_has_52_different_cards() {
        let full = std::iter::once(deal_all(Deck::full()));
        let shuffled =
            (0..20).map(|seed| deal_all(Deck::shuffled(&mut StdRng::seed_from_u64(seed))));
        for cards in full.chain(shuffled) {
            let different: HashSet<Card> = cards.iter().copied().collect();
            assert_eq!(cards.len(), 52);
            assert_eq!(different.len(), 52, "no card twice");
            for suit in Suit::ALL {
                assert_eq!(cards.iter().filter(|card| card.suit == suit).count(), 13);
            }
            for rank in Rank::ALL {
                assert_eq!(cards.iter().filter(|card| card.rank == rank).count(), 4);
            }
        }
    }
}
