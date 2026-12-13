// Works out what a hand is and which hand wins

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
