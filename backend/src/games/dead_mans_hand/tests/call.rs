// Calling
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};

fn call(game: &mut DeadMansHand, player: PlayerId) -> Result<(), GameError> {
    send(game, player, json!({ "kind": "call" }))
}

#[test]
fn a_call_puts_in_what_the_player_owes() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The button owes the whole big blind
    call(&mut game, order[0]).unwrap();
    assert_eq!(game.bet_of(order[0]), 20);
    assert_eq!(game.stack_of(order[0]), 1980);
    // The small blind only the other half
    call(&mut game, order[1]).unwrap();
    assert_eq!(game.bet_of(order[1]), 20);
    assert_eq!(game.stack_of(order[1]), 1980);
    assert_eq!(game.table.pot(), 60);
    // And the big blind is the last to act
    assert_eq!(game.turn, Some(order[2]));
}

#[test]
fn a_call_is_a_bet_in_the_ledger() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    call(&mut game, first).unwrap();
    let last = game.table.ledger().entries().last().copied();
    let bet = Entry {
        reason: Reason::Bet { from: first },
        chips: 20,
    };
    assert_eq!(last, Some(bet));
    assert!(game.table.chips_add_up());
}

#[test]
fn a_player_short_of_the_bet_calls_with_all_they_have() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    game.table
        .move_chips(Reason::Bet { from: first }, 1988)
        .unwrap();
    call(&mut game, first).unwrap();
    assert_eq!(game.bet_of(first), 12);
    assert_eq!(game.stack_of(first), 0);
}

#[test]
fn nobody_calls_when_there_is_nothing_to_call() {
    let mut game = started_game(&[4, 1, 7]);
    let big_blind = from_the_button(&game)[2];
    game.turn = Some(big_blind);
    let pot = game.table.pot();
    let error = call(&mut game, big_blind).unwrap_err();
    assert_eq!(error.code, "nothing_to_call");
    assert_eq!(game.table.pot(), pot);
    assert_eq!(game.turn, Some(big_blind));
}

#[test]
fn only_the_player_whose_turn_it_is_can_call() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    assert_eq!(call(&mut game, order[1]).unwrap_err().code, "not_your_turn");
    assert_eq!(game.bet_of(order[1]), 10);
}
