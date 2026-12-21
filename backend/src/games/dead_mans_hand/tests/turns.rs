// Whose turn it is
use super::*;

#[test]
fn the_player_after_the_big_blind_goes_first_before_the_flop() {
    for seed in 0..20 {
        let game = started_with_seed(&[4, 1, 7, 2, 9], seed);
        // The button, the small blind, the big blind, then them
        assert_eq!(game.turn, Some(from_the_button(&game)[3]), "seed {seed}");
    }
}

#[test]
fn with_three_players_the_button_goes_first_before_the_flop() {
    let game = started_game(&[4, 1, 7]);
    assert_eq!(game.turn, game.table.button());
}

#[test]
fn heads_up_the_button_goes_first_before_the_flop() {
    // The button paid the small blind, so the big blind still acts last
    let mut game = started_game(&[4, 1]);
    assert_eq!(game.turn, game.table.button());
    game.start_hand();
    assert_eq!(game.turn, game.table.button(), "the next hand");
}
