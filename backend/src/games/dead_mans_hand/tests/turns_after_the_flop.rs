// Who goes first after the flop, the turn and the river
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

// Everyone calls or checks until the next cards come out
fn to_the_next_cards(game: &mut DeadMansHand) {
    let cards = game.board.len();
    while game.board.len() == cards {
        let player = game.turn.expect("someone to act");
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, if owes { "call" } else { "check" });
    }
}

#[test]
fn the_small_blind_goes_first_after_the_flop() {
    for seed in 0..10 {
        let mut game = started_with_seed(&[4, 1, 7, 2], seed);
        to_the_next_cards(&mut game);
        assert_eq!(game.turn, Some(from_the_button(&game)[1]), "seed {seed}");
    }
}

#[test]
fn the_first_player_still_in_goes_first_when_the_small_blind_folded() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    act(&mut game, order[3], "call");
    act(&mut game, order[0], "call");
    act(&mut game, order[1], "fold");
    act(&mut game, order[2], "check");
    assert_eq!(game.board.len(), 3);
    assert_eq!(game.turn, Some(order[2]));
}

#[test]
fn players_all_in_are_skipped_for_the_first_turn() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The small blind has 100 and goes all in, the others call
    game.table
        .move_chips(Reason::Leave { from: order[1] }, 1900)
        .unwrap();
    act(&mut game, order[0], "call");
    act(&mut game, order[1], "all_in");
    act(&mut game, order[2], "call");
    act(&mut game, order[0], "call");
    assert_eq!(game.board.len(), 3);
    assert_eq!(game.turn, Some(order[2]));
}

#[test]
fn heads_up_the_big_blind_goes_first_after_the_flop_and_the_button_last() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    to_the_next_cards(&mut game);
    assert_eq!(game.turn, Some(order[1]));
    act(&mut game, order[1], "check");
    assert_eq!(game.turn, Some(order[0]));
}

#[test]
fn betting_goes_on_through_the_turn_and_the_river() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    for cards in [3, 4, 5] {
        to_the_next_cards(&mut game);
        assert_eq!(game.board.len(), cards);
        assert_eq!(game.turn, Some(order[1]), "{cards} cards out");
    }
    // A bet on the river, called by both
    let bet = json!({ "kind": "raise", "to": 100 });
    send(&mut game, order[1], bet).unwrap();
    act(&mut game, order[2], "call");
    act(&mut game, order[0], "call");
    // Betting is done, and the showdown pays out all 360
    assert_eq!(game.turn, None);
    assert_eq!(game.table.pot(), 0);
    assert_eq!(game.shown.len(), 3);
    assert!(game.table.chips_add_up());
}
