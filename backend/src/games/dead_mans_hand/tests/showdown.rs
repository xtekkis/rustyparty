// The showdown
use super::*;
use crate::games::dead_mans_hand::state::Chips;
use std::collections::HashSet;

fn cards(codes: &str) -> Vec<Card> {
    codes
        .split_whitespace()
        .map(|code| code.parse().unwrap())
        .collect()
}

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

// Calls and checks until the river is out
fn to_the_river(game: &mut DeadMansHand) {
    while game.board.len() < 5 {
        let player = game.turn.expect("someone to act");
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, if owes { "call" } else { "check" });
    }
}

// Known cards for these players and the board, in place of the shuffled ones
fn deal(game: &mut DeadMansHand, hands: &[(PlayerId, &str)], board: &str) {
    for &(player, hole) in hands {
        let hole: [Card; 2] = cards(hole).try_into().unwrap();
        game.hole_cards.insert(player, hole);
    }
    game.board = cards(board);
}

// Everyone checks the river
fn check_the_river(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        act(game, player, "check");
    }
}

#[test]
fn the_best_hand_takes_the_pot() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    to_the_river(&mut game);
    deal(
        &mut game,
        &[
            (order[0], "Ah Kd"),
            (order[1], "9s 9c"),
            (order[2], "Qh Jh"),
        ],
        "9h 5d 2c Kc 7s",
    );
    check_the_river(&mut game);
    // Three nines beat a pair of kings and queen high
    assert_eq!(game.stack_of(order[1]), 2040);
    assert_eq!(game.stack_of(order[0]), 1980);
    assert_eq!(game.stack_of(order[2]), 1980);
    assert_eq!(game.table.pot(), 0);
    assert!(game.table.chips_add_up());
}

#[test]
fn every_hand_still_in_is_shown_and_folded_ones_are_not() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    act(&mut game, order[3], "fold");
    to_the_river(&mut game);
    deal(
        &mut game,
        &[
            (order[0], "Ah Kd"),
            (order[1], "9s 9c"),
            (order[2], "Qh Jh"),
        ],
        "9h 5d 2c Kc 7s",
    );
    check_the_river(&mut game);
    let still_in = HashSet::from([order[0], order[1], order[2]]);
    assert_eq!(game.shown, still_in);
}

#[test]
fn the_best_five_of_seven_can_use_the_board() {
    // A straight on the board, and only one player can make it a flush
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    to_the_river(&mut game);
    deal(
        &mut game,
        &[(order[0], "Ad As"), (order[1], "2h 3c")],
        "10h Jh Qh Kh 9c",
    );
    check_the_river(&mut game);
    // The aces make a straight to the ace, but the two of hearts makes a flush
    assert_eq!(game.stack_of(order[1]), 2020);
}

#[test]
fn all_in_before_the_flop_goes_straight_to_the_showdown() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "call");
    assert_eq!(game.board.len(), 5);
    assert_eq!(game.table.pot(), 0);
    assert_eq!(game.shown.len(), 2);
    // Every chip bet is still between the two of them. A loser left with nothing comes back
    // with new chips, so those are left out
    let stacks = [game.stack_of(order[0]), game.stack_of(order[1])];
    let revived: Chips = game.comebacks.iter().map(|comeback| comeback.chips).sum();
    assert_eq!(stacks.iter().sum::<Chips>() - revived, 4000);
    assert!(game.table.chips_add_up());
    // Nobody acts once the hand is over
    assert_eq!(game.turn, None);
}
