// The game length clock, and the blind levels it sets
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
    // The phones count down to the first turn's timer, never the minute
    assert!(ctx.timers.iter().all(|&(timer, _)| timer != MINUTE_TIMER));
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

#[test]
fn the_blinds_double_at_each_fifth_of_the_game() {
    let (mut game, _) = game_of(40);
    let mut blinds = Vec::new();
    for minute in 0..40 {
        if minute % 8 == 0 {
            game.start_hand();
            blinds.push((game.blinds.small, game.blinds.big));
        }
        a_minute_passes(&mut game);
    }
    assert_eq!(
        blinds,
        [(10, 20), (20, 40), (40, 80), (80, 160), (160, 320)]
    );
}

#[test]
fn each_game_length_has_five_levels_of_its_own_size() {
    for (minutes, per_level) in [(20, 4), (40, 8), (60, 12)] {
        let (mut game, _) = game_of(minutes);
        assert_eq!(game.minutes_to_next_level(), Some(per_level), "{minutes}");
        for _ in 0..per_level {
            a_minute_passes(&mut game);
        }
        assert_eq!(game.blinds_for_now().big, 40, "{minutes}");
    }
}

#[test]
fn a_new_level_waits_for_the_next_hand() {
    let (mut game, _) = game_of(20);
    for _ in 0..4 {
        a_minute_passes(&mut game);
    }
    // Still the first hand: its blinds stay as they were, and go up at the next one
    assert_eq!((game.blinds.small, game.blinds.big), (10, 20));
    assert_eq!(game.minutes_to_next_level(), Some(0));
    game.start_hand();
    assert_eq!((game.blinds.small, game.blinds.big), (20, 40));
    assert_eq!(game.bet_to_match, 40);
    assert_eq!(game.minutes_to_next_level(), Some(4));
}

#[test]
fn the_last_level_lasts_until_the_end() {
    let (mut game, _) = game_of(20);
    for _ in 0..16 {
        a_minute_passes(&mut game);
    }
    game.start_hand();
    assert_eq!(game.minutes_to_next_level(), None);
    for _ in 0..10 {
        a_minute_passes(&mut game);
    }
    assert_eq!(game.blinds_for_now().big, 320);
}

#[test]
fn the_view_says_when_the_blinds_go_up() {
    let (mut game, _) = game_of(40);
    a_minute_passes(&mut game);
    let view = game.view_for(4);
    assert_eq!(view["minutes_left"], 39);
    assert_eq!(view["minutes_to_next_level"], 7);
}
