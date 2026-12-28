// The game ends when time runs out, after the hand being played
use super::*;
use crate::games::dead_mans_hand::clock::MINUTE_TIMER;

// A 20 minute game with the clock run to the end, in the middle of its first hand
fn out_of_time() -> DeadMansHand {
    let mut game = started_game(&[4, 1, 7]);
    game.length = Duration::from_secs(20 * 60);
    for _ in 0..20 {
        game.handle_timer(MINUTE_TIMER, &mut GameCtx::default());
    }
    game
}

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

#[test]
fn the_game_goes_on_while_there_is_time() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    assert!(!game.is_finished());
}

#[test]
fn the_hand_being_played_when_time_runs_out_is_finished_first() {
    let mut game = out_of_time();
    assert!(game.time_is_up());
    assert!(!game.is_finished());
    // The hand goes on as normal
    let first = game.turn.unwrap();
    act(&mut game, first, "call");
    assert!(!game.is_finished());
}

#[test]
fn the_game_is_over_once_that_hand_is_won_by_a_fold() {
    let mut game = out_of_time();
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    assert!(game.is_finished());
    assert_eq!(game.turn, None);
    assert!(game.table.chips_add_up());
}

#[test]
fn the_game_is_over_once_that_hand_reaches_a_showdown() {
    let mut game = out_of_time();
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(&mut game, player, if owes { "call" } else { "check" });
    }
    assert_eq!(game.board.len(), 5);
    assert!(game.is_finished());
}

#[test]
fn time_running_out_between_hands_ends_the_game_at_once() {
    let mut game = started_game(&[4, 1, 7]);
    game.length = Duration::from_secs(20 * 60);
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    for _ in 0..19 {
        game.handle_timer(MINUTE_TIMER, &mut GameCtx::default());
    }
    assert!(!game.is_finished());
    game.handle_timer(MINUTE_TIMER, &mut GameCtx::default());
    assert!(game.is_finished());
}
