// When a betting round is over. Before the flop, that's when the flop comes out
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::Chips;

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

fn raise_to(game: &mut DeadMansHand, player: PlayerId, to: Chips) {
    send(game, player, json!({ "kind": "raise", "to": to })).unwrap();
}

#[test]
fn the_round_is_over_once_everyone_has_called_and_the_big_blind_checks() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "call");
    act(&mut game, order[1], "call");
    // Everyone has matched, but the big blind hasn't had their say
    assert!(!game.round_is_over());
    assert_eq!(game.turn, Some(order[2]));
    act(&mut game, order[2], "check");
    assert_eq!(game.board.len(), 3, "the flop is out");
    // A new round, starting with the small blind
    assert_eq!(game.turn, Some(order[1]));
}

#[test]
fn a_raise_gives_everyone_else_another_turn() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "call");
    act(&mut game, order[1], "call");
    raise_to(&mut game, order[2], 60);
    // Round again to the button and the small blind, who owe 40 each
    assert_eq!(game.turn, Some(order[0]));
    act(&mut game, order[0], "call");
    assert_eq!(game.turn, Some(order[1]));
    act(&mut game, order[1], "call");
    assert_eq!(game.board.len(), 3, "the flop is out");
}

#[test]
fn folding_to_a_raise_still_ends_the_round_once_the_rest_have_called() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    raise_to(&mut game, order[3], 100);
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "call");
    act(&mut game, order[2], "call");
    assert_eq!(game.board.len(), 3, "the flop is out");
    // A new round, starting with the small blind
    assert_eq!(game.turn, Some(order[1]));
}

#[test]
fn heads_up_the_round_ends_when_the_big_blind_checks() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    // The button is the small blind and goes first
    act(&mut game, order[0], "call");
    assert_eq!(game.turn, Some(order[1]));
    act(&mut game, order[1], "check");
    assert_eq!(game.board.len(), 3, "the flop is out");
}

#[test]
fn the_round_is_over_when_everyone_left_is_all_in() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "fold");
    // The big blind still has to answer the all-in
    assert_eq!(game.turn, Some(order[2]));
    act(&mut game, order[2], "call");
    // Nobody can bet any more, so every card comes out
    assert_eq!(game.board.len(), 5);
    assert_eq!(game.turn, None);
}

#[test]
fn after_a_short_all_in_only_the_players_who_owe_act_again() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    raise_to(&mut game, order[0], 100);
    // The small blind has 150 in all and goes all in, 50 short of a full raise
    game.table
        .move_chips(Reason::Leave { from: order[1] }, 1850)
        .unwrap();
    act(&mut game, order[1], "all_in");
    act(&mut game, order[2], "call");
    // The button owes 50, and can only call or fold
    assert_eq!(game.turn, Some(order[0]));
    assert!(!game.round_is_over());
    act(&mut game, order[0], "call");
    assert_eq!(game.board.len(), 3, "the flop is out");
}
