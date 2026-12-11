// A standard deck's ranks and suits, shared by every game played with playing cards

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
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
