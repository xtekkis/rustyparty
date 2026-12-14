// What each hand is, and which one wins
use crate::games::cards::Card;
use crate::games::dead_mans_hand::evaluator::{HandRank, rank};

// Five cards written as codes, like "As Kd 10h 7c 2s"
fn hand(codes: &str) -> [Card; 5] {
    let cards: Vec<Card> = codes
        .split(' ')
        .map(|code| code.parse().expect("a card"))
        .collect();
    cards.try_into().expect("five cards")
}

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

#[test]
fn two_cards_of_a_rank_are_one_pair() {
    assert_eq!(rank(&hand("Jh Jc 9s 5d 3c")), HandRank::OnePair);
    // Wherever the two cards are
    assert_eq!(rank(&hand("2s Kd 9h 5c 2d")), HandRank::OnePair);
}

#[test]
fn two_pairs_are_two_pair() {
    assert_eq!(rank(&hand("As Ac 8s 8c 9d")), HandRank::TwoPair);
    assert_eq!(rank(&hand("4h Qd 10c Qs 4c")), HandRank::TwoPair);
}

#[test]
fn nothing_matching_is_high_card() {
    assert_eq!(rank(&hand("Ah Qc 8d 5s 3h")), HandRank::HighCard);
}

#[test]
fn three_cards_of_a_rank_are_three_of_a_kind() {
    assert_eq!(rank(&hand("7s 7d 7c Kh 2s")), HandRank::ThreeOfAKind);
    assert_eq!(rank(&hand("Ac 4h 9s 4d 4c")), HandRank::ThreeOfAKind);
}

#[test]
fn four_cards_of_a_rank_are_four_of_a_kind() {
    assert_eq!(rank(&hand("Qc Qd Qh Qs 4d")), HandRank::FourOfAKind);
    assert_eq!(rank(&hand("2c 2d Ah 2h 2s")), HandRank::FourOfAKind);
}

#[test]
fn five_cards_of_a_suit_are_a_flush() {
    for codes in [
        "Ad Jd 8d 5d 2d",
        "3s Ks 9s 6s 10s",
        "4h 7h Jh Qh 2h",
        "9c 2c Ac 6c Jc",
    ] {
        assert_eq!(rank(&hand(codes)), HandRank::Flush, "{codes}");
    }
}

#[test]
fn four_cards_of_a_suit_are_not_a_flush() {
    assert_eq!(rank(&hand("Ad Jd 8d 5d 2h")), HandRank::HighCard);
    assert_eq!(rank(&hand("Ah Jd 8d 5d 2d")), HandRank::HighCard);
    assert_eq!(rank(&hand("Ad Jd 8d 5d 5h")), HandRank::OnePair);
}
