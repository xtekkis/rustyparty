// The hand hint in each player's view, as the host set it
use super::*;
use crate::games::dead_mans_hand::hint::have;

fn cards(codes: &str) -> Vec<Card> {
    codes
        .split_whitespace()
        .map(|code| code.parse().unwrap())
        .collect()
}

// A game with this hint setting, where player 4 holds these cards and the board is this
fn with_cards(hint: HandHint, hole: &str, board: &str) -> DeadMansHand {
    let mut game = started_game(&[4, 1, 7]);
    game.hint = hint;
    game.hole_cards.insert(4, cards(hole).try_into().unwrap());
    game.board = cards(board);
    game
}

#[test]
fn before_the_flop_you_have_a_pair_or_your_high_card() {
    let hole = |codes| cards(codes).try_into().unwrap();
    assert_eq!(have(&hole("9h 9d"), &[]), "One pair");
    assert_eq!(have(&hole("Ah Kd"), &[]), "High card");
}

#[test]
fn the_full_hint_says_what_you_have_and_what_you_are_aiming_for() {
    let game = with_cards(HandHint::HandAndAiming, "Ah 8h", "Kh 4h 2c");
    assert_eq!(
        game.view_for(4)["hint"],
        json!({ "have": "High card", "aiming_for": ["Flush"] })
    );
}

#[test]
fn your_hand_alone_leaves_out_what_you_are_aiming_for() {
    let game = with_cards(HandHint::Hand, "Ah 8h", "Kh 4h 2c");
    assert_eq!(game.view_for(4)["hint"], json!({ "have": "High card" }));
}

#[test]
fn no_hint_when_the_host_turned_it_off() {
    let game = with_cards(HandHint::Off, "Ah 8h", "Kh 4h 2c");
    assert_eq!(game.view_for(4)["hint"], Value::Null);
}

#[test]
fn nothing_to_aim_for_before_the_flop_or_after_the_river() {
    let game = with_cards(HandHint::HandAndAiming, "9h 9d", "");
    assert_eq!(
        game.view_for(4)["hint"],
        json!({ "have": "One pair", "aiming_for": [] })
    );
    let game = with_cards(HandHint::HandAndAiming, "9h 9d", "9c 4h 2c Kd 7s");
    assert_eq!(
        game.view_for(4)["hint"],
        json!({ "have": "Three of a kind", "aiming_for": [] })
    );
}

#[test]
fn each_player_gets_their_own_hint_and_nobody_else_s() {
    let mut game = with_cards(HandHint::HandAndAiming, "9h 9d", "9c 4h 2c");
    game.hole_cards
        .insert(1, cards("Ah Kd").try_into().unwrap());
    assert_eq!(game.view_for(4)["hint"]["have"], "Three of a kind");
    assert_eq!(game.view_for(1)["hint"]["have"], "High card");
    // Someone not dealt in gets no hint
    assert_eq!(game.view_for(9)["hint"], Value::Null);
}

#[test]
fn no_hint_after_you_fold() {
    let mut game = with_cards(HandHint::HandAndAiming, "9h 9d", "");
    game.folded.insert(4);
    assert_eq!(game.view_for(4)["hint"], Value::Null);
}
