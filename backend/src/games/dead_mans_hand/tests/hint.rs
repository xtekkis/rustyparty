// The hand hint: what one more shared card could give you
use crate::games::cards::Card;
use crate::games::dead_mans_hand::hint::aiming_for;

// What a player holding these two cards is aiming for, with these shared cards
fn aiming(hole: &str, board: &str) -> Vec<&'static str> {
    let card = |code: &str| -> Card { code.parse().expect("a card") };
    let hole: Vec<Card> = hole.split_whitespace().map(card).collect();
    let board: Vec<Card> = board.split_whitespace().map(card).collect();
    aiming_for(&hole.try_into().expect("two cards"), &board)
}

#[test]
fn four_in_a_row_aims_for_a_straight() {
    // A five or a ten finishes it
    assert_eq!(aiming("9h 8d", "7c 6s 2d"), ["Straight"]);
    // So can one card in the middle
    assert_eq!(aiming("9h 7d", "6c 5s Kd"), ["Straight"]);
    // After the turn too
    assert_eq!(aiming("9h 8d", "7c 6s 2d Kh"), ["Straight"]);
}

#[test]
fn two_cards_short_of_a_straight_aims_for_nothing() {
    assert_eq!(aiming("9h 2d", "7c 5s Kd"), Vec::<&str>::new());
}

#[test]
fn four_of_a_suit_aims_for_a_flush() {
    assert_eq!(aiming("Ah 8h", "Kh 4h 2c"), ["Flush"]);
    // Two of yours and two shared after the turn
    assert_eq!(aiming("Ah 8h", "Kh 4h 2c 9s"), ["Flush"]);
}

#[test]
fn three_of_a_suit_is_two_cards_short_of_a_flush() {
    assert_eq!(aiming("Ah 8h", "Kh 4c 2c"), Vec::<&str>::new());
}

#[test]
fn a_flush_and_a_straight_draw_aim_for_both_best_first() {
    assert_eq!(aiming("9h 8h", "7h 6c 2h"), ["Flush", "Straight"]);
}

#[test]
fn two_pair_aims_for_a_full_house() {
    // Another king or another seven
    assert_eq!(aiming("Ks Kd", "7c 7h 2s"), ["Full house"]);
}

#[test]
fn three_of_a_kind_aims_for_four_of_a_kind_and_a_full_house() {
    // The last king, or pairing a seven or a two
    assert_eq!(
        aiming("Ks Kd", "Kc 7h 2s"),
        ["Four of a kind", "Full house"]
    );
}

#[test]
fn four_of_a_straight_flush_aims_for_it() {
    // The five or ten of hearts finish it; any heart is a flush, any five or ten a straight
    assert_eq!(
        aiming("9h 8h", "7h 6h 2c"),
        ["Straight flush", "Flush", "Straight"]
    );
}

#[test]
fn four_of_a_royal_flush_aims_for_it_by_name() {
    // The ace of hearts is a royal flush, the nine a straight flush
    assert_eq!(
        aiming("Jh 10h", "Qh Kh 2c"),
        ["Royal flush", "Straight flush", "Flush", "Straight"]
    );
}

#[test]
fn a_kind_of_hand_you_already_have_isnt_aimed_for() {
    // A flush already: another heart or a higher flush isn't news
    assert_eq!(aiming("Ah 8h", "Kh 4h 2h"), Vec::<&str>::new());
    // A straight already: a ten for a higher straight isn't news either
    assert_eq!(aiming("9h 8d", "7c 6s 5d"), Vec::<&str>::new());
    // But a straight that can become a straight flush still aims for it
    assert_eq!(aiming("9h 8h", "7h 6h 5d"), ["Straight flush", "Flush"]);
}

#[test]
fn a_draw_that_doesnt_use_your_cards_isnt_yours() {
    // Four in a row shared after the turn: a five or a ten is a straight for everyone
    assert_eq!(aiming("Kc 2d", "9c 8d 7h 6s"), Vec::<&str>::new());
    // With a jack, a ten makes your straight higher than theirs, so it counts
    assert_eq!(aiming("Jc 2d", "9c 8d 7h 6s"), ["Straight"]);
}

#[test]
fn each_kind_of_hand_can_be_the_only_one_aimed_for() {
    // Your cards, the flop, a turn card that adds nothing, and the one kind aimed for
    let cases = [
        // High card now, a five or a ten
        ("9h 8d", "7c 6s 2d", "3c", "Straight"),
        // High card now, any heart
        ("Ah 8h", "Kh 4h 2c", "9s", "Flush"),
        // Two pair now, a king or a seven
        ("Ks Kd", "7c 7h 2s", "9d", "Full house"),
        // A full house now, the last king. Another seven is still a full house
        ("Ks Kd", "Kc 7h 7s", "2d", "Four of a kind"),
        // A flush now, the five or ten of hearts
        ("9h 8h", "7h 6h 2h", "Kc", "Straight flush"),
        // A king-high straight flush now, the ace of hearts
        ("Jh 10h", "Qh Kh 9h", "2c", "Royal flush"),
    ];
    for (hole, flop, turn, kind) in cases {
        assert_eq!(aiming(hole, flop), [kind], "{hole} on {flop}");
        let after_turn = format!("{flop} {turn}");
        assert_eq!(aiming(hole, &after_turn), [kind], "{hole} on {after_turn}");
    }
}

#[test]
fn draws_on_the_shared_cards_alone_are_ignored() {
    // Four hearts in a row shared: the straight flush, a flush and a straight are everyone's
    assert_eq!(aiming("Kc 2d", "9h 8h 7h 6h"), Vec::<&str>::new());
    // Two pair shared: a seven or a two is a full house for everyone
    assert_eq!(aiming("4c 3d", "7c 7h 2s 2d"), Vec::<&str>::new());
    // Three sevens shared: the last seven is everyone's, but pairing your three or two is yours
    assert_eq!(aiming("3c 2d", "7c 7h 7s Kd"), ["Full house"]);
}

#[test]
fn nothing_is_aimed_for_before_the_flop_or_after_the_river() {
    // Before the flop there are no shared cards to build on
    assert_eq!(aiming("9h 8h", ""), Vec::<&str>::new());
    // After the river there are no more cards to come
    assert_eq!(aiming("Ah 8h", "Kh 4h 2c 9s 3d"), Vec::<&str>::new());
}
