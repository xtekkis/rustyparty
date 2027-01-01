// Broke players sit out the next hand
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use std::collections::HashSet;

// Takes every chip this player has, as if they'd lost them earlier in the hand
fn go_broke(game: &mut DeadMansHand, player: PlayerId) {
    let stack = game.stack_of(player);
    game.table
        .move_chips(Reason::Leave { from: player }, stack)
        .unwrap();
}

// Everyone folds to the big blind, which ends the hand
fn fold_round(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        let kind = if owes { "fold" } else { "check" };
        send(game, player, json!({ "kind": kind })).unwrap();
    }
}

fn seat_state(game: &DeadMansHand, player: PlayerId) -> Value {
    let view = game.view_for(player);
    let seats = view["seats"].as_array().unwrap();
    seats.iter().find(|seat| seat["player"] == player).unwrap()["state"].clone()
}

#[test]
fn a_player_with_no_chips_when_the_hand_ends_is_dead() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let button = game.table.button().unwrap();
    go_broke(&mut game, button);
    fold_round(&mut game);
    assert_eq!(game.dead, HashSet::from([button]));
    assert_eq!(seat_state(&game, button), "dead");
}

#[test]
fn the_dead_get_no_cards_and_pay_no_blinds() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let button = game.table.button().unwrap();
    go_broke(&mut game, button);
    fold_round(&mut game);
    for _ in 0..4 {
        game.start_hand();
        assert!(!game.hole_cards.contains_key(&button));
        assert_eq!(game.bet_of(button), 0);
        assert_eq!(game.players_from_the_button().len(), 3);
        assert_ne!(game.turn, Some(button));
        fold_round(&mut game);
    }
}

#[test]
fn the_button_skips_the_dead() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    fold_round(&mut game);
    // The player who'd get the button next is dead
    game.dead.insert(order[1]);
    game.start_hand();
    assert_eq!(game.table.button(), Some(order[2]));
}

#[test]
fn players_with_chips_are_not_dead() {
    let mut game = started_game(&[4, 1, 7]);
    fold_round(&mut game);
    assert!(game.dead.is_empty());
}

#[test]
fn a_dead_player_who_leaves_is_forgotten() {
    let mut game = started_game(&[4, 1, 7]);
    let button = game.table.button().unwrap();
    go_broke(&mut game, button);
    fold_round(&mut game);
    game.player_left(button, &mut GameCtx::default());
    assert!(game.dead.is_empty());
}

#[test]
fn with_only_one_player_holding_chips_the_broke_one_is_not_left_dead() {
    // There's no hand to sit out and bet on, so they come back at once
    let mut game = started_game(&[4, 1]);
    let button = game.table.button().unwrap();
    go_broke(&mut game, button);
    fold_round(&mut game);
    assert!(game.dead.is_empty());
    game.start_hand();
    assert!(game.hand_running);
}
