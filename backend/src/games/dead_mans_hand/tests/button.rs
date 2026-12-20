// The dealer button: where it starts and how it moves
use super::*;
use std::collections::HashSet;

#[test]
fn anyone_can_get_the_first_button() {
    let players = [4, 1, 7];
    let first: HashSet<PlayerId> = (0..50)
        .filter_map(|seed| started_with_seed(&players, seed).table.button())
        .collect();
    assert_eq!(first, HashSet::from(players));
}

#[test]
fn the_button_moves_one_seat_each_hand_and_goes_round() {
    let players = [4, 1, 7];
    let mut game = started_game(&players);
    let first = game.table.button().unwrap();
    let start = players.iter().position(|&player| player == first).unwrap();
    // Twice round the table
    for hand in 1..=6 {
        game.start_hand();
        let expected = players[(start + hand) % players.len()];
        assert_eq!(game.table.button(), Some(expected), "hand {hand}");
    }
}

#[test]
fn two_players_take_turns_with_the_button() {
    let mut game = started_game(&[1, 2]);
    let first = game.table.button();
    game.start_hand();
    assert_ne!(game.table.button(), first);
    game.start_hand();
    assert_eq!(game.table.button(), first);
}
