// The game length clock
use super::*;
use crate::games::dead_mans_hand::clock::MINUTE_TIMER;

const MINUTE: Duration = Duration::from_secs(60);

// A game of this many minutes, and what it asked the room for when it started
fn game_of(minutes: u64) -> (DeadMansHand, GameCtx) {
    let mut game = DeadMansHand::new(
        Duration::from_secs(minutes * 60),
        HandHint::HandAndAiming,
        StdRng::seed_from_u64(1),
    );
    let mut ctx = GameCtx::default();
    game.start(&[4, 1, 7], &mut ctx);
    (game, ctx)
}

// The room's minute timer goes off, and what the game asked for next
fn a_minute_passes(game: &mut DeadMansHand) -> GameCtx {
    let mut ctx = GameCtx::default();
    game.handle_timer(MINUTE_TIMER, &mut ctx);
    ctx
}

#[test]
fn the_clock_starts_with_the_game_without_changing_the_phones_countdown() {
    let (game, ctx) = game_of(40);
    assert_eq!(ctx.background_timers, [(MINUTE_TIMER, MINUTE)]);
    assert!(ctx.timers.is_empty());
    assert_eq!(game.minutes_left(), 40);
    assert_eq!(game.view_for(4)["minutes_left"], 40);
}

#[test]
fn each_minute_counts_down_and_asks_for_the_next() {
    let (mut game, _) = game_of(40);
    for minutes_left in (1..40).rev() {
        let ctx = a_minute_passes(&mut game);
        assert_eq!(game.minutes_left(), minutes_left);
        assert_eq!(ctx.background_timers, [(MINUTE_TIMER, MINUTE)]);
    }
    assert!(!game.time_is_up());
}

#[test]
fn the_clock_stops_when_time_is_up() {
    for minutes in [20, 40, 60] {
        let (mut game, _) = game_of(minutes);
        let mut last = GameCtx::default();
        for _ in 0..minutes {
            last = a_minute_passes(&mut game);
        }
        assert!(game.time_is_up(), "{minutes} minutes");
        assert_eq!(game.minutes_left(), 0);
        // No timer for a minute after the end
        assert!(last.background_timers.is_empty());
    }
}

#[test]
fn a_stray_timer_after_the_end_changes_nothing() {
    let (mut game, _) = game_of(20);
    for _ in 0..25 {
        a_minute_passes(&mut game);
    }
    assert_eq!(game.minutes_played, 20);
}

#[test]
fn other_timers_dont_move_the_clock() {
    let (mut game, _) = game_of(40);
    game.handle_timer(99, &mut GameCtx::default());
    assert_eq!(game.minutes_left(), 40);
}
