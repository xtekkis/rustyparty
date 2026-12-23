// Whole betting rounds played with real actions, checking whose turn it is before each one
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::Chips;

fn fold() -> Value {
    json!({ "kind": "fold" })
}

fn check() -> Value {
    json!({ "kind": "check" })
}

fn call() -> Value {
    json!({ "kind": "call" })
}

fn raise(to: Chips) -> Value {
    json!({ "kind": "raise", "to": to })
}

fn all_in() -> Value {
    json!({ "kind": "all_in" })
}

// Each action by the seat that many steps from the button, which has to have the turn
fn play(game: &mut DeadMansHand, moves: Vec<(usize, Value)>) {
    let order = from_the_button(game);
    for (number, (seat, action)) in moves.into_iter().enumerate() {
        let label = format!("move {number}, {action}");
        assert_eq!(game.turn, Some(order[seat]), "{label}");
        if let Err(error) = send(game, order[seat], action) {
            panic!("{label} was refused: {}", error.code);
        }
    }
}

// The round is over, and the pot holds exactly the bets made in it
fn assert_round_over(game: &DeadMansHand, pot: Chips) {
    assert!(game.round_is_over());
    assert_eq!(game.turn, None);
    assert_eq!(game.table.pot(), pot);
    assert_eq!(game.round_bets.values().sum::<Chips>(), pot);
    assert!(game.table.chips_add_up());
}

#[test]
fn everyone_calls_then_the_big_blind_checks() {
    // With the button in every seat
    for seed in 0..20 {
        let mut game = started_with_seed(&[4, 1, 7, 2, 9], seed);
        play(
            &mut game,
            vec![
                (3, call()),
                (4, call()),
                (0, call()),
                (1, call()),
                (2, check()),
            ],
        );
        assert_round_over(&game, 100);
    }
}

#[test]
fn raises_and_folds_round_a_full_table() {
    let mut game = started_game(&[4, 1, 7, 2, 9, 3]);
    play(
        &mut game,
        vec![
            (3, raise(60)),
            (4, fold()),
            (5, call()),
            // Up by 140 from 60
            (0, raise(200)),
            (1, fold()),
            (2, call()),
            (3, call()),
            // Seat 4 folded, so it's seat 5's turn again
            (5, fold()),
        ],
    );
    // The small blind's 10, seat 5's 60, and 200 from three players
    assert_round_over(&game, 670);
}

#[test]
fn heads_up_raise_and_reraise() {
    let mut game = started_game(&[4, 1]);
    play(
        &mut game,
        vec![(0, raise(60)), (1, raise(200)), (0, call())],
    );
    assert_round_over(&game, 400);
}

#[test]
fn a_player_all_in_is_passed_over_for_the_rest_of_the_round() {
    let mut game = started_game(&[4, 1, 7, 2]);
    // The button only has 300
    let button = from_the_button(&game)[0];
    game.table
        .move_chips(Reason::Leave { from: button }, 1700)
        .unwrap();
    play(
        &mut game,
        vec![
            (3, call()),
            // Up by 280, a full raise
            (0, all_in()),
            (1, call()),
            (2, raise(900)),
            (3, call()),
            // The button has nothing left, so the small blind is next
            (1, call()),
        ],
    );
    assert_round_over(&game, 300 + 900 * 3);
}

#[test]
fn players_out_of_turn_change_nothing_in_the_middle_of_a_round() {
    let mut game = started_game(&[4, 1, 7, 2]);
    play(&mut game, vec![(3, raise(60)), (0, call())]);
    let order = from_the_button(&game);
    let pot = game.table.pot();
    for (player, action) in [
        (order[2], call()),
        (order[3], fold()),
        (order[0], raise(500)),
    ] {
        let error = send(&mut game, player, action).unwrap_err();
        assert_eq!(error.code, "not_your_turn");
    }
    assert_eq!(game.table.pot(), pot);
    assert_eq!(game.turn, Some(order[1]));
}
