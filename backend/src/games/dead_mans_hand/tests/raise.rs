// Raising, and the minimum raise
use super::*;
use crate::games::dead_mans_hand::state::Chips;

fn raise(game: &mut DeadMansHand, player: PlayerId, to: Chips) -> Result<(), GameError> {
    send(game, player, json!({ "kind": "raise", "to": to }))
}

fn error_code(result: Result<(), GameError>) -> &'static str {
    result.unwrap_err().code
}

#[test]
fn a_raise_sets_the_new_bet_to_match() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    raise(&mut game, order[0], 60).unwrap();
    assert_eq!(game.bet_of(order[0]), 60);
    assert_eq!(game.stack_of(order[0]), 1940);
    assert_eq!(game.bet_to_match, 60);
    assert_eq!(game.turn, Some(order[1]));
    assert!(game.table.chips_add_up());
}

#[test]
fn the_first_raise_is_at_least_the_big_blind() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    // 20 to match, so 40 is the smallest raise
    assert_eq!(error_code(raise(&mut game, first, 39)), "raise_too_small");
    assert_eq!(error_code(raise(&mut game, first, 20)), "raise_too_small");
    assert_eq!(game.bet_of(first), 0);
    raise(&mut game, first, 40).unwrap();
}

#[test]
fn a_raise_is_at_least_the_last_raise() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // Up by 80
    raise(&mut game, order[0], 100).unwrap();
    let result = raise(&mut game, order[1], 179);
    assert_eq!(error_code(result), "raise_too_small");
    // The small blind only adds what's missing from their 10
    raise(&mut game, order[1], 180).unwrap();
    assert_eq!(game.bet_of(order[1]), 180);
    assert_eq!(game.stack_of(order[1]), 1820);
    // Up by 300, which is now the smallest raise
    raise(&mut game, order[2], 480).unwrap();
    assert_eq!(game.min_raise, 300);
}

#[test]
fn nobody_raises_with_chips_they_dont_have() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    let result = raise(&mut game, first, 2001);
    assert_eq!(error_code(result), "not_enough_chips");
    assert_eq!(game.stack_of(first), 2000);
    // Their whole stack is fine
    raise(&mut game, first, 2000).unwrap();
    assert_eq!(game.stack_of(first), 0);
}

#[test]
fn only_the_player_whose_turn_it_is_can_raise() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    assert_eq!(error_code(raise(&mut game, order[1], 100)), "not_your_turn");
    assert_eq!(game.bet_to_match, 20);
}

#[test]
fn a_raise_without_an_amount_isnt_understood() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    for action in [
        json!({ "kind": "raise" }),
        json!({ "kind": "raise", "to": -40 }),
        json!({ "kind": "raise", "to": "lots" }),
    ] {
        let result = send(&mut game, first, action.clone());
        assert_eq!(error_code(result), "unknown_action", "{action}");
    }
}

#[test]
fn the_minimum_raise_starts_over_each_hand() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    raise(&mut game, first, 500).unwrap();
    game.start_hand();
    assert_eq!((game.bet_to_match, game.min_raise), (20, 20));
}
