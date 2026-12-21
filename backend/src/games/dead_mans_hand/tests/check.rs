// Checking
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::Chips;

fn check(game: &mut DeadMansHand, player: PlayerId) -> Result<(), GameError> {
    send(game, player, json!({ "kind": "check" }))
}

// As if everyone had put in this much this round, the turn with this player
fn everyone_bet(game: &mut DeadMansHand, chips: Chips, turn: PlayerId) {
    for seat in game.table.seats() {
        game.round_bets.insert(seat.player, chips);
    }
    game.bet_to_match = chips;
    game.turn = Some(turn);
}

#[test]
fn the_blinds_count_as_bets() {
    let game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    assert_eq!(game.bet_of(order[1]), 10);
    assert_eq!(game.bet_of(order[2]), 20);
    assert_eq!(game.bet_of(order[0]), 0);
    assert_eq!(game.bet_to_match, 20);
}

#[test]
fn nobody_can_check_while_they_owe_chips() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    assert_eq!(check(&mut game, first).unwrap_err().code, "cannot_check");
    assert_eq!(game.turn, Some(first));
    // Not even the small blind, 10 short
    let order = from_the_button(&game);
    game.turn = Some(order[1]);
    assert_eq!(check(&mut game, order[1]).unwrap_err().code, "cannot_check");
}

#[test]
fn the_big_blind_can_check_once_everyone_has_called() {
    let mut game = started_game(&[4, 1, 7]);
    let big_blind = from_the_button(&game)[2];
    everyone_bet(&mut game, 20, big_blind);
    check(&mut game, big_blind).unwrap();
    assert_ne!(game.turn, Some(big_blind));
}

#[test]
fn with_no_bets_everyone_can_check_in_turn() {
    // As it will be after the flop
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    everyone_bet(&mut game, 0, order[1]);
    check(&mut game, order[1]).unwrap();
    assert_eq!(game.turn, Some(order[2]));
    check(&mut game, order[2]).unwrap();
    assert_eq!(game.turn, Some(order[0]));
}

#[test]
fn a_short_big_blind_still_sets_the_full_bet() {
    let mut game = started_game(&[4, 1, 7]);
    // The big blind of the next hand, left with 5 chips
    let short = from_the_button(&game)[0];
    game.table
        .move_chips(Reason::Bet { from: short }, 1995)
        .unwrap();
    game.start_hand();
    assert_eq!(game.bet_of(short), 5);
    assert_eq!(game.bet_to_match, 20);
}

#[test]
fn checking_moves_no_chips() {
    let mut game = started_game(&[4, 1, 7]);
    let big_blind = from_the_button(&game)[2];
    everyone_bet(&mut game, 20, big_blind);
    let (entries, pot) = (game.table.ledger().entries().len(), game.table.pot());
    check(&mut game, big_blind).unwrap();
    assert_eq!(game.table.ledger().entries().len(), entries);
    assert_eq!(game.table.pot(), pot);
}
