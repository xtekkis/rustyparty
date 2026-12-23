// The turn and the river, and running the cards out when nobody can bet
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use std::collections::HashSet;

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

// Everyone calls the big blind, and the big blind checks
fn to_the_flop(game: &mut DeadMansHand) {
    while game.board.is_empty() {
        let player = game.turn.expect("someone to act");
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, if owes { "call" } else { "check" });
    }
}

#[test]
fn one_card_for_the_turn_and_one_for_the_river() {
    let mut game = started_game(&[4, 1, 7]);
    to_the_flop(&mut game);
    game.next_cards();
    assert_eq!(game.board.len(), 4, "the turn");
    game.next_cards();
    assert_eq!(game.board.len(), 5, "the river");
    // Nothing comes after the river
    game.next_cards();
    assert_eq!(game.board.len(), 5);
    assert_eq!(game.deck.len(), 52 - 6 - 5);
}

#[test]
fn every_shared_card_is_different_from_the_rest() {
    let mut game = started_game(&(1..=10).collect::<Vec<_>>());
    to_the_flop(&mut game);
    game.next_cards();
    game.next_cards();
    let mut seen: HashSet<Card> = game.hole_cards.values().flatten().copied().collect();
    for card in &game.board {
        assert!(seen.insert(*card), "{card} was dealt twice");
    }
}

#[test]
fn the_turn_and_the_river_each_start_a_fresh_betting_round() {
    let mut game = started_game(&[4, 1, 7]);
    to_the_flop(&mut game);
    for street in ["turn", "river"] {
        game.round_bets.insert(4, 100);
        game.bet_to_match = 100;
        game.next_cards();
        assert!(game.round_bets.is_empty(), "{street}");
        assert_eq!(game.bet_to_match, 0, "{street}");
    }
}

#[test]
fn all_in_before_the_flop_runs_every_card_out() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "call");
    assert_eq!(game.board.len(), 5);
    assert_eq!(game.turn, None);
}

#[test]
fn one_player_with_chips_left_has_nobody_to_bet_against() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The big blind has 3,000, so calling the button's 2,000 leaves them 1,000
    game.table
        .move_chips(Reason::Comeback { to: order[2] }, 1000)
        .unwrap();
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "fold");
    act(&mut game, order[2], "call");
    // The big blind still has 1,000, but nobody to bet against
    assert_eq!(game.stack_of(order[2]), 1000);
    assert_eq!(game.board.len(), 5);
}

#[test]
fn two_players_with_chips_still_bet_after_the_flop() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The button has 300 and goes all in, the other two call
    game.table
        .move_chips(Reason::Leave { from: order[0] }, 1700)
        .unwrap();
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "call");
    act(&mut game, order[2], "call");
    assert_eq!(game.board.len(), 3);
}
