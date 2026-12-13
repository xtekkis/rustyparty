// What each hand is, and which one wins
use crate::games::dead_mans_hand::evaluator::HandRank;

#[test]
fn better_hands_rank_higher() {
    // Best first, as the Hands sheet lists them
    let best_first = [
        HandRank::StraightFlush,
        HandRank::FourOfAKind,
        HandRank::FullHouse,
        HandRank::Flush,
        HandRank::Straight,
        HandRank::ThreeOfAKind,
        HandRank::TwoPair,
        HandRank::OnePair,
        HandRank::HighCard,
    ];
    assert!(best_first.is_sorted_by(|better, worse| better > worse));
}
