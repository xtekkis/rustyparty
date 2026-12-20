// Posting the blinds at the start of a hand
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};
use crate::games::dead_mans_hand::state::Chips;

// The blinds paid so far: who, and how much
fn blinds_paid(game: &DeadMansHand) -> Vec<(PlayerId, Chips)> {
    let blind = |entry: &Entry| match entry.reason {
        Reason::Blind { from } => Some((from, entry.chips)),
        _ => None,
    };
    game.table
        .ledger()
        .entries()
        .iter()
        .filter_map(blind)
        .collect()
}

// The players in order, starting with the one who has the button
fn from_the_button(game: &DeadMansHand) -> Vec<PlayerId> {
    (0..game.table.seats().len())
        .filter_map(|steps| game.table.seat_after_button(steps))
        .map(|seat| seat.player)
        .collect()
}

fn stack(game: &DeadMansHand, player: PlayerId) -> Chips {
    let mut seats = game.table.seats().iter();
    seats.find(|seat| seat.player == player).unwrap().stack()
}

#[test]
fn the_two_players_after_the_button_pay_10_and_20() {
    // Enough seeds for the button to start in every seat, so the blinds go round the end too
    for seed in 0..20 {
        let game = started_with_seed(&[4, 1, 7, 2], seed);
        let order = from_the_button(&game);
        assert_eq!(blinds_paid(&game), [(order[1], 10), (order[2], 20)]);
        assert_eq!(game.table.pot(), 30);
        let stacks: Vec<Chips> = order.iter().map(|&player| stack(&game, player)).collect();
        assert_eq!(stacks, [2000, 1990, 1980, 2000]);
    }
}

#[test]
fn the_blinds_move_with_the_button() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    game.start_hand();
    assert_eq!(
        blinds_paid(&game)[2..],
        [(order[2], 10), (order[3], 20)],
        "the second hand"
    );
}

#[test]
fn with_two_players_the_button_pays_the_small_blind() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    assert_eq!(blinds_paid(&game), [(order[0], 10), (order[1], 20)]);
    // They swap for the next hand
    game.start_hand();
    assert_eq!(blinds_paid(&game)[2..], [(order[1], 10), (order[0], 20)]);
}

#[test]
fn with_three_players_the_button_pays_nothing() {
    let game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    assert_eq!(blinds_paid(&game), [(order[1], 10), (order[2], 20)]);
}

#[test]
fn a_player_short_of_the_blind_pays_all_they_have() {
    let mut game = started_game(&[4, 1, 7, 2]);
    // The big blind of the next hand, left with 5 chips
    let short = from_the_button(&game)[3];
    game.table
        .move_chips(Reason::Bet { from: short }, 1995)
        .unwrap();
    game.start_hand();
    assert_eq!(blinds_paid(&game).last(), Some(&(short, 5)));
    assert_eq!(stack(&game, short), 0);
    assert!(game.table.chips_add_up());
}
