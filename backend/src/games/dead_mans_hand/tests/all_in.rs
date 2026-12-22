// Going all in, and skipping players who are
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::Chips;

fn all_in(game: &mut DeadMansHand, player: PlayerId) -> Result<(), GameError> {
    send(game, player, json!({ "kind": "all_in" }))
}

fn raise(game: &mut DeadMansHand, player: PlayerId, to: Chips) {
    send(game, player, json!({ "kind": "raise", "to": to })).unwrap();
}

// Takes chips off a player before the hand goes on, as if they'd lost them earlier
fn leave_with(game: &mut DeadMansHand, player: PlayerId, chips: Chips) {
    let extra = game.stack_of(player) - chips;
    game.table
        .move_chips(Reason::Leave { from: player }, extra)
        .unwrap();
}

#[test]
fn all_in_puts_in_every_chip_and_raises_the_bet() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    all_in(&mut game, first).unwrap();
    assert_eq!(game.stack_of(first), 0);
    assert_eq!(game.bet_of(first), 2000);
    assert_eq!(game.bet_to_match, 2000);
    // Up by 1,980, the next raise has to be at least that
    assert_eq!(game.min_raise, 1980);
    assert!(game.table.chips_add_up());
}

#[test]
fn all_in_for_less_than_the_bet_leaves_the_bet_as_it_was() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    raise(&mut game, order[0], 500);
    // The small blind has 300 in all
    leave_with(&mut game, order[1], 290);
    all_in(&mut game, order[1]).unwrap();
    assert_eq!(game.bet_of(order[1]), 300);
    assert_eq!((game.bet_to_match, game.min_raise), (500, 480));
}

#[test]
fn a_short_all_in_raise_keeps_the_minimum_raise() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    raise(&mut game, order[0], 100);
    // 150 in all: 50 more than the bet, less than the 80 a raise needs
    leave_with(&mut game, order[1], 140);
    all_in(&mut game, order[1]).unwrap();
    assert_eq!((game.bet_to_match, game.min_raise), (150, 80));
}

#[test]
fn players_all_in_are_skipped() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    // The player after the big blind goes all in, and the button calls all 2,000
    all_in(&mut game, order[3]).unwrap();
    assert_eq!(game.turn, Some(order[0]));
    send(&mut game, order[0], json!({ "kind": "call" })).unwrap();
    send(&mut game, order[1], json!({ "kind": "fold" })).unwrap();
    // The big blind calls too, so everyone still in is all in
    send(&mut game, order[2], json!({ "kind": "call" })).unwrap();
    assert_eq!(game.turn, None, "everyone else is all in or folded");
}

#[test]
fn a_call_with_the_last_chips_is_all_in_too() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    leave_with(&mut game, order[0], 15);
    send(&mut game, order[0], json!({ "kind": "call" })).unwrap();
    send(&mut game, order[1], json!({ "kind": "call" })).unwrap();
    send(&mut game, order[2], json!({ "kind": "check" })).unwrap();
    // Going round again, the button has nothing left and is skipped
    assert_ne!(game.turn, Some(order[0]));
}
