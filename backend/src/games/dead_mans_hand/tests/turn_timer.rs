// The 30 second turn timer, and 10 seconds for a dropped phone
use super::*;
use crate::games::dead_mans_hand::clock::{AWAY_TURN_TIME, TURN_TIME};

// A started game, and what it asked the room for
fn game_and_ctx() -> (DeadMansHand, GameCtx) {
    let mut game = DeadMansHand::new(
        Duration::from_secs(40 * 60),
        HandHint::HandAndAiming,
        StdRng::seed_from_u64(1),
    );
    let mut ctx = GameCtx::default();
    game.start(&[4, 1, 7], &mut ctx);
    (game, ctx)
}

// This player acts, and the game's requests for the room
fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) -> GameCtx {
    let mut ctx = GameCtx::default();
    let action = with_id(json!({ "kind": kind }));
    game.handle_action(player, action, &mut ctx).unwrap();
    ctx
}

// The turn timer goes off
fn time_runs_out(game: &mut DeadMansHand, timer: TimerId) -> GameCtx {
    let mut ctx = GameCtx::default();
    game.handle_timer(timer, &mut ctx);
    ctx
}

#[test]
fn the_first_turn_gets_30_seconds_on_the_phones_countdown() {
    let (game, ctx) = game_and_ctx();
    assert_eq!(ctx.timers, [(game.turn_timer(), TURN_TIME)]);
}

#[test]
fn every_new_turn_gets_its_own_timer() {
    let (mut game, start) = game_and_ctx();
    let first_timer = start.timers[0].0;
    let first = game.turn.unwrap();
    let ctx = act(&mut game, first, "call");
    assert_eq!(ctx.timers, [(game.turn_timer(), TURN_TIME)]);
    assert_ne!(game.turn_timer(), first_timer);
}

#[test]
fn a_refused_action_doesnt_restart_the_clock() {
    let (mut game, _) = game_and_ctx();
    let first = game.turn.unwrap();
    let mut ctx = GameCtx::default();
    let check = with_id(json!({ "kind": "check" }));
    game.handle_action(first, check, &mut ctx).unwrap_err();
    assert!(ctx.timers.is_empty());
}

#[test]
fn time_running_out_folds_a_player_who_owes_chips() {
    let (mut game, _) = game_and_ctx();
    let first = game.turn.unwrap();
    let timer = game.turn_timer();
    let ctx = time_runs_out(&mut game, timer);
    assert!(game.folded.contains(&first));
    // And the next player's 30 seconds start
    assert_ne!(game.turn, Some(first));
    assert_eq!(ctx.timers, [(game.turn_timer(), TURN_TIME)]);
}

#[test]
fn time_running_out_checks_when_nothing_is_owed() {
    let (mut game, _) = game_and_ctx();
    let order = from_the_button(&game);
    act(&mut game, order[0], "call");
    act(&mut game, order[1], "call");
    // The big blind owes nothing, so they check and the flop comes out
    let timer = game.turn_timer();
    time_runs_out(&mut game, timer);
    assert!(!game.folded.contains(&order[2]));
    assert_eq!(game.board.len(), 3);
}

#[test]
fn a_timer_for_a_turn_already_played_is_ignored() {
    let (mut game, start) = game_and_ctx();
    let old_timer = start.timers[0].0;
    let first = game.turn.unwrap();
    act(&mut game, first, "call");
    let turn = game.turn;
    time_runs_out(&mut game, old_timer);
    assert_eq!(game.turn, turn);
    assert!(game.folded.is_empty());
}

#[test]
fn no_timer_once_the_hand_is_over() {
    let (mut game, _) = game_and_ctx();
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    let ctx = act(&mut game, order[1], "fold");
    assert_eq!(game.turn, None);
    assert!(ctx.timers.is_empty());
}

#[test]
fn a_dropped_phone_s_turn_gets_10_seconds() {
    let (mut game, _) = game_and_ctx();
    let first = game.turn.unwrap();
    let mut ctx = GameCtx::default();
    game.player_away(first, &mut ctx);
    // A new, shorter timer for the same turn
    assert_eq!(ctx.timers, [(game.turn_timer(), AWAY_TURN_TIME)]);
    assert_eq!(game.turn, Some(first));
}

#[test]
fn the_30_second_timer_from_before_the_drop_is_ignored() {
    let (mut game, start) = game_and_ctx();
    let first = game.turn.unwrap();
    game.player_away(first, &mut GameCtx::default());
    time_runs_out(&mut game, start.timers[0].0);
    assert_eq!(game.turn, Some(first));
    // The 10 second one is the real one
    let timer = game.turn_timer();
    time_runs_out(&mut game, timer);
    assert!(game.folded.contains(&first));
}

#[test]
fn a_player_away_gets_10_seconds_on_their_next_turn_too() {
    let (mut game, _) = game_and_ctx();
    let order = from_the_button(&game);
    game.player_away(order[1], &mut GameCtx::default());
    // Not their turn yet, so nothing changes now
    let ctx = act(&mut game, order[0], "call");
    assert_eq!(game.turn, Some(order[1]));
    assert_eq!(ctx.timers, [(game.turn_timer(), AWAY_TURN_TIME)]);
}

#[test]
fn a_player_back_gets_30_seconds_again() {
    let (mut game, _) = game_and_ctx();
    let order = from_the_button(&game);
    game.player_away(order[1], &mut GameCtx::default());
    game.player_back(order[1], &mut GameCtx::default());
    let ctx = act(&mut game, order[0], "call");
    assert_eq!(ctx.timers, [(game.turn_timer(), TURN_TIME)]);
}

#[test]
fn a_phone_down_before_the_game_starts_gets_10_seconds_from_the_first_turn() {
    // The same luck as game_and_ctx, so the same player goes first
    let first = game_and_ctx().0.turn.unwrap();
    let mut game = DeadMansHand::new(
        Duration::from_secs(40 * 60),
        HandHint::HandAndAiming,
        StdRng::seed_from_u64(1),
    );
    // The room says who's away just before the start
    game.player_away(first, &mut GameCtx::default());
    let mut ctx = GameCtx::default();
    game.start(&[4, 1, 7], &mut ctx);
    assert_eq!(game.turn, Some(first));
    assert_eq!(ctx.timers, [(game.turn_timer(), AWAY_TURN_TIME)]);
}
