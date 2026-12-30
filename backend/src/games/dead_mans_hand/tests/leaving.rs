// Players who leave for good fold and take their stack
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

fn leave(game: &mut DeadMansHand, player: PlayerId) {
    game.player_left(player, &mut GameCtx::default());
}

fn seated(game: &DeadMansHand) -> Vec<PlayerId> {
    game.table.seats().iter().map(|seat| seat.player).collect()
}

#[test]
fn leaving_on_your_turn_folds_and_passes_the_turn() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    leave(&mut game, order[3]);
    assert_eq!(game.turn, Some(order[0]));
    assert!(!seated(&game).contains(&order[3]));
}

#[test]
fn the_stack_leaves_through_the_ledger() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    leave(&mut game, order[0]);
    let entries = game.table.ledger().entries();
    let gone = Entry {
        reason: Reason::Leave { from: order[0] },
        chips: 2000,
    };
    assert_eq!(entries.last(), Some(&gone));
    assert!(game.table.chips_add_up());
}

#[test]
fn leaving_out_of_turn_folds_without_moving_the_turn() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    leave(&mut game, order[1]);
    assert_eq!(game.turn, Some(order[3]));
    // Their small blind stays in the pot
    assert_eq!(game.table.pot(), 30);
    assert!(game.table.chips_add_up());
}

#[test]
fn the_last_player_left_in_wins_what_the_leaver_put_in() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    // The big blind leaves while it's the button's turn
    leave(&mut game, order[1]);
    assert_eq!(game.turn, None);
    // The button wins the pot: their own 10 and the big blind's 20
    assert_eq!(game.stack_of(order[0]), 2020);
    assert!(game.table.chips_add_up());
}

#[test]
fn chips_a_leaver_bet_still_go_to_the_showdown_winner() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "call");
    act(&mut game, order[1], "call");
    act(&mut game, order[2], "check");
    // The button leaves on the flop with their 20 in the pot
    leave(&mut game, order[0]);
    while let Some(player) = game.turn {
        act(&mut game, player, "check");
    }
    assert_eq!(game.table.pot(), 0);
    let stacks = game.stack_of(order[1]) + game.stack_of(order[2]);
    assert_eq!(stacks, 1980 + 1980 + 60);
    assert!(game.table.chips_add_up());
}

#[test]
fn the_button_leaving_between_hands_passes_it_to_the_next_seat() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    act(&mut game, order[3], "fold");
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    leave(&mut game, order[0]);
    game.start_hand();
    assert_eq!(game.table.button(), Some(order[1]));
}

#[test]
fn a_seat_before_the_button_leaving_keeps_the_button_moving_as_before() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    act(&mut game, order[3], "fold");
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    leave(&mut game, order[3]);
    game.start_hand();
    assert_eq!(game.table.button(), Some(order[1]));
}

#[test]
fn someone_not_at_the_table_leaving_changes_nothing() {
    let mut game = started_game(&[4, 1, 7]);
    let (turn, entries) = (game.turn, game.table.ledger().entries().len());
    leave(&mut game, 9);
    assert_eq!(game.turn, turn);
    assert_eq!(game.table.ledger().entries().len(), entries);
}
