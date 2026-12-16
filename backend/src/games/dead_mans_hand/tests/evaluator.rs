// What each hand is, and which one wins
use std::collections::{BTreeMap, BTreeSet};

use crate::games::cards::{Card, Deck};
use crate::games::dead_mans_hand::evaluator::{HandRank, best_of, evaluate, rank};

// Any number of cards written as codes, like "As Kd 10h"
fn cards(codes: &str) -> Vec<Card> {
    codes
        .split(' ')
        .map(|code| code.parse().expect("a card"))
        .collect()
}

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

#[test]
fn five_ranks_in_a_row_are_a_straight() {
    assert_eq!(rank(&hand("10c 9d 8s 7h 6c")), HandRank::Straight);
    // In any order
    assert_eq!(rank(&hand("4d 2s 6h 3c 5s")), HandRank::Straight);
    // Up to the ace
    assert_eq!(rank(&hand("Kh 10s Ad Jc Qs")), HandRank::Straight);
}

#[test]
fn a_gap_or_a_pair_breaks_a_straight() {
    assert_eq!(rank(&hand("10c 9d 8s 7h 5c")), HandRank::HighCard);
    assert_eq!(rank(&hand("10c 9d 8s 7h 7c")), HandRank::OnePair);
    // It doesn't carry on past the ace
    assert_eq!(rank(&hand("Qs Kd Ah 2c 3s")), HandRank::HighCard);
}

#[test]
fn the_ace_also_counts_low_in_a_straight() {
    assert_eq!(rank(&hand("Ah 2c 3s 4d 5h")), HandRank::Straight);
    assert_eq!(rank(&hand("4d 2c Ah 5h 3s")), HandRank::Straight);
    // Low only goes up to the five
    assert_eq!(rank(&hand("Ah 2c 3s 4d 6h")), HandRank::HighCard);
    assert_eq!(rank(&hand("Ah 3c 4s 5d 6h")), HandRank::HighCard);
}

#[test]
fn three_of_a_rank_and_two_of_another_are_a_full_house() {
    assert_eq!(rank(&hand("Ks Kh Kd 7c 7h")), HandRank::FullHouse);
    // The pair can be the higher of the two
    assert_eq!(rank(&hand("Ah 2c 2s Ad 2h")), HandRank::FullHouse);
}

#[test]
fn a_straight_all_of_one_suit_is_a_straight_flush() {
    assert_eq!(rank(&hand("9h 8h 7h 6h 5h")), HandRank::StraightFlush);
    // The ace counts low here too
    assert_eq!(rank(&hand("Ac 2c 3c 4c 5c")), HandRank::StraightFlush);
    // And high: a royal flush
    assert_eq!(rank(&hand("As Ks Qs Js 10s")), HandRank::StraightFlush);
}

#[test]
fn a_straight_with_a_card_of_another_suit_is_only_a_straight() {
    assert_eq!(rank(&hand("9h 8h 7h 6h 5d")), HandRank::Straight);
    assert_eq!(rank(&hand("As Ks Qs Jh 10s")), HandRank::Straight);
}

#[test]
fn a_better_kind_of_hand_wins() {
    // One of each kind, worst first
    let worst_first = [
        "Ah Qc 8d 5s 3h",
        "2s 2d 4c 6h 8s",
        "3s 3d 2c 2h 4s",
        "2s 2d 2c 4h 5s",
        "Ah 2c 3s 4d 5h",
        "2d 4d 6d 8d 10d",
        "2s 2d 2c 3h 3s",
        "2s 2d 2c 2h 3s",
        "Ac 2c 3c 4c 5c",
    ];
    let hands: Vec<_> = worst_first
        .iter()
        .map(|codes| evaluate(&hand(codes)))
        .collect();
    assert!(hands.is_sorted_by(|worse, better| worse < better));
    // Even the lowest of a kind beats the highest of the kind below it
    assert!(evaluate(&hand("Ah 2c 3s 4d 5h")) > evaluate(&hand("As Ad Ac Kh Qs")));
    assert!(evaluate(&hand("2s 2d 3c 3h 4s")) > evaluate(&hand("As Ad Kc Qh Js")));
}

// The first hand beats the second
fn beats(winner: &str, loser: &str) {
    assert!(
        evaluate(&hand(winner)) > evaluate(&hand(loser)),
        "{winner} should beat {loser}"
    );
}

#[test]
fn the_higher_pair_wins_then_the_kickers() {
    beats("Ks Kd 4c 3h 2s", "Qs Qd Ac Kh Js");
    beats("As Ad Kc 3h 2s", "Ah Ac Qd Jh 10s");
    // The kickers count all the way down
    beats("9s 9d Ac Kh 3s", "9h 9c Ad Kd 2s");
}

#[test]
fn two_pair_goes_by_the_top_pair_then_the_other_then_the_kicker() {
    beats("Ks Kd 2c 2h 3s", "Qs Qd Jc Jh As");
    beats("Ks Kd 5c 5h 3s", "Kh Kc 4d 4s As");
    beats("Ks Kd 5c 5h 4s", "Kh Kc 5d 5s 3s");
}

#[test]
fn three_and_four_of_a_kind_go_by_their_rank_then_the_kickers() {
    beats("8s 8d 8c 3h 2s", "7s 7d 7c Ah Ks");
    beats("8s 8d 8c Ah 2s", "8h 8d 8c Kh Qs");
    beats("3s 3d 3c 3h 2s", "2s 2d 2c 2h As");
    beats("Qs Qd Qc Qh 5s", "Qs Qd Qc Qh 4s");
}

#[test]
fn a_full_house_goes_by_its_three_then_its_pair() {
    beats("Ks Kd Kc 2h 2s", "Qs Qd Qc Ah As");
    beats("Ks Kd Kc 7h 7s", "Kh Kd Kc 6h 6s");
}

#[test]
fn a_flush_or_high_card_goes_card_by_card_from_the_top() {
    beats("Ad Jd 8d 5d 2d", "Kh Qh Jh 9h 7h");
    beats("Ad Jd 8d 5d 3d", "Ah Jh 8h 5h 2h");
    beats("Ah Qc 8d 5s 3h", "Ad Qs 8c 5h 2h");
}

#[test]
fn a_straight_goes_by_its_top_card() {
    beats("7c 6d 5s 4h 3c", "6c 5d 4s 3h 2c");
    beats("As Kd Qc Jh 10s", "Ks Qd Jc 10h 9s");
    // With the ace low, the five is the top card: the lowest straight there is
    beats("6c 5d 4s 3h 2c", "Ah 2c 3s 4d 5h");
    beats("6h 5h 4h 3h 2h", "Ac 2c 3c 4c 5c");
}

#[test]
fn a_royal_flush_beats_every_other_straight_flush() {
    beats("As Ks Qs Js 10s", "Kh Qh Jh 10h 9h");
    beats("As Ks Qs Js 10s", "Ac 2c 3c 4c 5c");
}

// The best five out of these cards, as codes in the order they're given
fn best_five(codes: &str) -> (HandRank, Vec<String>) {
    let best = best_of(&cards(codes)).expect("at least five cards");
    let mut five: Vec<String> = best.cards.iter().map(|card| card.to_string()).collect();
    let order: Vec<String> = codes.split(' ').map(String::from).collect();
    five.sort_by_key(|code| order.iter().position(|given| given == code));
    (best.hand.rank, five)
}

#[test]
fn the_best_five_of_seven_are_picked() {
    // Your two cards and the five shared ones
    let (rank, five) = best_five("As Ks Qs Js 10s 2d 3c");
    assert_eq!(rank, HandRank::StraightFlush);
    assert_eq!(five, ["As", "Ks", "Qs", "Js", "10s"]);
    // A flush with one of your cards
    assert_eq!(best_five("Ah 2c Kh Qh 7h 5h 9d").0, HandRank::Flush);
    // The shared cards can be the best hand on their own
    let (rank, five) = best_five("2c 3d Ah Kh Qh Jh 10h");
    assert_eq!(rank, HandRank::StraightFlush);
    assert_eq!(five, ["Ah", "Kh", "Qh", "Jh", "10h"]);
}

#[test]
fn the_best_two_pairs_and_kicker_are_picked_from_three_pairs() {
    let best = best_of(&cards("Ks Kd Qc Qh 2s 2d 9c")).expect("seven cards");
    assert_eq!(best.hand, evaluate(&hand("Ks Kd Qc Qh 9c")));
}

#[test]
fn five_or_six_cards_work_too_and_fewer_give_nothing() {
    // After the flop and after the turn
    assert_eq!(best_five("7s 7d 7c 2h 2s").0, HandRank::FullHouse);
    assert_eq!(best_five("7s 7d 7c 2h 2s 7h").0, HandRank::FourOfAKind);
    assert!(best_of(&cards("As Ks Qs Js")).is_none());
}

#[test]
fn every_hand_has_a_name_and_a_detail() {
    // The name, then the line under it
    let named = |codes| {
        let hand = evaluate(&hand(codes));
        format!("{}: {}", hand.name(), hand.detail().unwrap_or_default())
    };
    assert_eq!(named("Ah Qc 8d 5s 3h"), "High card: Ace high");
    assert_eq!(named("Jh Jc 9s 5d 3c"), "One pair: Jacks");
    assert_eq!(named("As Ac 8s 8c 9d"), "Two pair: Aces and eights");
    assert_eq!(named("6s 6d 6c Kh 2s"), "Three of a kind: Sixes");
    assert_eq!(named("10c 9d 8s 7h 6c"), "Straight: Ten high");
    assert_eq!(named("Ah 2c 3s 4d 5h"), "Straight: Five high");
    assert_eq!(named("Ad Jd 8d 5d 2d"), "Flush: Ace high");
    assert_eq!(named("Ks Kh Kd 7c 7h"), "Full house: Kings over sevens");
    assert_eq!(named("7c 7d 7h 7s 4d"), "Four of a kind: Sevens");
    assert_eq!(named("9h 8h 7h 6h 5h"), "Straight flush: Nine high");
}

#[test]
fn an_ace_high_straight_flush_is_a_royal_flush() {
    let royal = evaluate(&hand("As Ks Qs Js 10s"));
    assert_eq!(royal.name(), "Royal flush");
    assert_eq!(royal.detail(), None, "the name says it all");
    // Only ace high
    let king_high = evaluate(&hand("Kh Qh Jh 10h 9h"));
    assert_eq!(king_high.name(), "Straight flush");
    assert_eq!(king_high.detail().as_deref(), Some("King high"));
    assert_eq!(evaluate(&hand("Ac 2c 3c 4c 5c")).name(), "Straight flush");
    // An ace-high straight in mixed suits is only a straight
    assert_eq!(evaluate(&hand("As Kd Qs Js 10s")).name(), "Straight");
}

#[test]
fn every_five_card_hand_comes_out_as_often_as_it_should() {
    let deck: Vec<Card> = {
        let mut deck = Deck::full();
        std::iter::from_fn(|| deck.deal()).collect()
    };
    let mut kinds: BTreeMap<HandRank, usize> = BTreeMap::new();
    let mut strengths = BTreeSet::new();
    let mut royal_flushes = 0;
    // Every way to pick five of the 52, each once
    for a in 0..52 {
        for b in a + 1..52 {
            for c in b + 1..52 {
                for d in c + 1..52 {
                    for e in d + 1..52 {
                        let hand = evaluate(&[deck[a], deck[b], deck[c], deck[d], deck[e]]);
                        *kinds.entry(hand.rank).or_default() += 1;
                        royal_flushes += usize::from(hand.is_royal_flush());
                        strengths.insert(hand);
                    }
                }
            }
        }
    }
    // The well-known counts
    assert_eq!(
        kinds,
        BTreeMap::from([
            (HandRank::HighCard, 1_302_540),
            (HandRank::OnePair, 1_098_240),
            (HandRank::TwoPair, 123_552),
            (HandRank::ThreeOfAKind, 54_912),
            (HandRank::Straight, 10_200),
            (HandRank::Flush, 5_108),
            (HandRank::FullHouse, 3_744),
            (HandRank::FourOfAKind, 624),
            (HandRank::StraightFlush, 40),
        ])
    );
    assert_eq!(royal_flushes, 4);
    // Hands that tie count once: there are exactly 7,462 different strengths
    assert_eq!(strengths.len(), 7_462);
}

// Two players' best hands from their own two cards and the same shared five
fn showdown(first: &str, second: &str, shared: &str) -> std::cmp::Ordering {
    let best = |hole: &str| {
        best_of(&cards(&format!("{hole} {shared}")))
            .expect("seven cards")
            .hand
    };
    best(first).cmp(&best(second))
}

#[test]
fn the_same_hand_in_other_suits_ties() {
    assert_eq!(
        evaluate(&hand("Ad Jd 8d 5d 2d")),
        evaluate(&hand("Ac Jc 8c 5c 2c"))
    );
    assert_eq!(
        evaluate(&hand("Ah 2c 3s 4d 5h")),
        evaluate(&hand("As 2d 3c 4h 5s"))
    );
    assert_eq!(
        evaluate(&hand("Ks Kd 7c 7h 2s")),
        evaluate(&hand("Kh Kc 7d 7s 2d"))
    );
}

#[test]
fn players_who_both_play_the_shared_cards_tie() {
    // A straight on the table beats both players' own cards
    assert_eq!(
        showdown("2c 3d", "4h 2s", "10s 9h 8d 7c 6s"),
        std::cmp::Ordering::Equal
    );
    // A royal flush on the table: everyone still in has it
    assert_eq!(
        showdown("2c 3d", "Ac Kc", "As Ks Qs Js 10s"),
        std::cmp::Ordering::Equal
    );
}

#[test]
fn only_the_best_five_cards_count() {
    // Both have aces with K Q J from the table; the sixth and seventh cards don't count
    assert_eq!(
        showdown("Ah 3c", "Ad 2s", "As Kd Qc Jh 7s"),
        std::cmp::Ordering::Equal
    );
    // Same two pair on the table, and the queen kicker there beats both players' own cards
    assert_eq!(
        showdown("5c 4d", "6h 3s", "Ks Kd 9c 9h Qs"),
        std::cmp::Ordering::Equal
    );
}

#[test]
fn a_kicker_in_your_own_cards_still_decides() {
    // The table's queen is beaten by one player's king
    assert_eq!(
        showdown("Kc 4d", "6h 3s", "As Ad 9c 9h Qs"),
        std::cmp::Ordering::Greater
    );
}
