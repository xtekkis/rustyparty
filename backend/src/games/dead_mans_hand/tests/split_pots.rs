// Tied hands share the pot, and who gets the chips that don't divide
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

// Known cards for these players and the board, in place of the shuffled ones
fn deal(game: &mut DeadMansHand, hands: &[(PlayerId, &str)], board: &str) {
    let cards = |codes: &str| -> Vec<Card> {
        codes
            .split_whitespace()
            .map(|code| code.parse().unwrap())
            .collect()
    };
    for &(player, hole) in hands {
        game.hole_cards
            .insert(player, cards(hole).try_into().unwrap());
    }
    game.board = cards(board);
}

// Calls and checks until the hand is over
fn check_down(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, if owes { "call" } else { "check" });
    }
}

#[test]
fn everyone_playing_the_board_shares_the_pot() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // A straight to the ace on the board beats anything in their hands
    deal(
        &mut game,
        &[
            (order[0], "2c 3d"),
            (order[1], "4h 5s"),
            (order[2], "7c 8d"),
        ],
        "10h Jd Qc Ks Ac",
    );
    check_down(&mut game);
    for player in order {
        assert_eq!(game.stack_of(player), 2000);
    }
    assert!(game.table.chips_add_up());
}

#[test]
fn two_equal_hands_split_and_a_folded_player_gets_nothing() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // 20 each before the flop
    act(&mut game, order[0], "call");
    act(&mut game, order[1], "call");
    act(&mut game, order[2], "check");
    deal(
        &mut game,
        &[
            (order[0], "2c 3d"),
            (order[1], "Ah 9s"),
            (order[2], "Ad 9c"),
        ],
        "Ac Kd 7h 4s 2h",
    );
    // The button folds on the flop
    act(&mut game, order[1], "check");
    act(&mut game, order[2], "check");
    act(&mut game, order[0], "fold");
    check_down(&mut game);
    // A pair of aces with the same kickers: 30 each from the 60
    assert_eq!(game.stack_of(order[1]), 2010);
    assert_eq!(game.stack_of(order[2]), 2010);
    assert_eq!(game.stack_of(order[0]), 1980);
}

#[test]
fn a_side_pot_can_be_split_while_the_main_pot_is_not() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The button has 300 and goes all in with the best hand. The other two tie for the rest
    game.table
        .move_chips(Reason::Leave { from: order[0] }, 1700)
        .unwrap();
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "call");
    act(&mut game, order[2], "call");
    send(&mut game, order[1], json!({ "kind": "raise", "to": 500 })).unwrap();
    act(&mut game, order[2], "call");
    deal(
        &mut game,
        &[
            (order[0], "Ad As"),
            (order[1], "Kd 9s"),
            (order[2], "Kh 9c"),
        ],
        "Kc 7h 2s 4d 3h",
    );
    check_down(&mut game);
    // The aces take the 900 main pot, the two kings split the 1,000 side pot
    assert_eq!(game.stack_of(order[0]), 900);
    assert_eq!(game.stack_of(order[1]), 1700);
    assert_eq!(game.stack_of(order[2]), 1700);
    assert!(game.table.chips_add_up());
}

#[test]
fn odd_chips_go_one_each_from_the_left_of_the_button() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    // 20 each before the flop makes 80, which three can't share evenly
    check_down_to_the_flop(&mut game);
    // Three straights to the ace tie, the small blind has only king high
    deal(
        &mut game,
        &[
            (order[0], "Ac 5d"),
            (order[1], "3d 4h"),
            (order[2], "Ad 6s"),
            (order[3], "Ah 7c"),
        ],
        "10h Jd Qc Ks 2c",
    );
    check_down(&mut game);
    // 26 each and 2 left over. The small blind lost, so the first two winners after the
    // button get one each, and the button, last round, doesn't
    assert_eq!(game.stack_of(order[2]), 1980 + 27);
    assert_eq!(game.stack_of(order[3]), 1980 + 27);
    assert_eq!(game.stack_of(order[0]), 1980 + 26);
    assert_eq!(game.stack_of(order[1]), 1980);
    assert!(game.table.chips_add_up());
}

// Everyone calls the big blind, and the big blind checks
fn check_down_to_the_flop(game: &mut DeadMansHand) {
    while game.board.is_empty() {
        let player = game.turn.expect("someone to act");
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, if owes { "call" } else { "check" });
    }
}
