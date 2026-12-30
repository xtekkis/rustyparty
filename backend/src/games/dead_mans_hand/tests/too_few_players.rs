// The game ends when fewer than 2 players are still seated
use super::*;

fn leave(game: &mut DeadMansHand, player: PlayerId) {
    game.player_left(player, &mut GameCtx::default());
}

#[test]
fn the_game_goes_on_with_two_players_left() {
    let mut game = started_game(&[4, 1, 7]);
    leave(&mut game, 7);
    assert!(!game.is_finished());
}

#[test]
fn the_game_ends_when_one_player_is_left() {
    let mut game = started_game(&[4, 1, 7]);
    leave(&mut game, 7);
    leave(&mut game, 1);
    assert!(game.is_finished());
    assert_eq!(game.turn, None);
    // The last player took the pot, so no chips are left in the middle
    assert_eq!(game.table.pot(), 0);
    assert!(game.table.chips_add_up());
}

#[test]
fn heads_up_one_leaving_ends_it_mid_hand() {
    let mut game = started_game(&[4, 1]);
    leave(&mut game, 1);
    assert!(game.is_finished());
    assert_eq!(game.stack_of(4), 2020);
}

#[test]
fn dropped_phones_dont_end_the_game() {
    // Their seats wait for them, so the game plays on with 10 second turns
    let mut game = started_game(&[4, 1]);
    game.player_away(1, &mut GameCtx::default());
    game.player_away(4, &mut GameCtx::default());
    assert!(!game.is_finished());
}

#[test]
fn players_sitting_out_still_count() {
    let mut game = started_game(&[4, 1, 7]);
    game.sitting_out.insert(1);
    leave(&mut game, 7);
    assert!(!game.is_finished());
}
