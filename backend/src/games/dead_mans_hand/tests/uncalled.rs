// The part of a bet nobody called goes back to its owner
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};
use crate::games::dead_mans_hand::state::Chips;

fn act(game: &mut DeadMansHand, player: PlayerId, action: Value) {
    send(game, player, action).unwrap();
}

fn kind(name: &str) -> Value {
    json!({ "kind": name })
}

// The ledger entries since this many
fn entries_since(game: &DeadMansHand, count: usize) -> Vec<Entry> {
    game.table.ledger().entries()[count..].to_vec()
}

fn refund(player: PlayerId, chips: Chips) -> Entry {
    Entry {
        reason: Reason::Refund { to: player },
        chips,
    }
}

fn win(player: PlayerId, chips: Chips) -> Entry {
    Entry {
        reason: Reason::Win { to: player },
        chips,
    }
}

#[test]
fn a_raise_nobody_calls_comes_back_as_a_refund() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], json!({ "kind": "raise", "to": 300 }));
    let before = game.table.ledger().entries().len();
    act(&mut game, order[1], kind("fold"));
    act(&mut game, order[2], kind("fold"));
    // 280 above the big blind's 20 was never called. The blinds are what was won
    assert_eq!(
        entries_since(&game, before),
        [refund(order[0], 280), win(order[0], 50)]
    );
    assert_eq!(game.stack_of(order[0]), 2030);
    assert!(game.table.chips_add_up());
}

#[test]
fn a_bigger_all_in_gets_back_what_the_short_caller_couldnt_match() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    // The big blind only has 300 to call with
    game.table
        .move_chips(Reason::Leave { from: order[1] }, 1700)
        .unwrap();
    act(&mut game, order[0], kind("all_in"));
    let before = game.table.ledger().entries().len();
    act(&mut game, order[1], kind("call"));
    let entries = entries_since(&game, before);
    // Their call, then 1,700 back to the button, then 600 to whoever won
    assert_eq!(entries[1], refund(order[0], 1700));
    // Only the wins: a loser left with nothing also gets comeback chips after
    let wins = entries[2..]
        .iter()
        .filter(|entry| matches!(entry.reason, Reason::Win { .. }));
    let won: Chips = wins.map(|entry| entry.chips).sum();
    assert_eq!(won, 600);
    assert!(game.table.chips_add_up());
}

#[test]
fn nothing_comes_back_when_the_bet_was_called() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], json!({ "kind": "raise", "to": 300 }));
    act(&mut game, order[1], kind("call"));
    act(&mut game, order[2], kind("fold"));
    game.return_uncalled_bet();
    let refunds = game
        .table
        .ledger()
        .entries()
        .iter()
        .filter(|entry| matches!(entry.reason, Reason::Refund { .. }))
        .count();
    assert_eq!(refunds, 0);
}

#[test]
fn the_big_blind_gets_back_the_half_nobody_matched() {
    // The small blind's 10 matched half of the big blind's 20. The other 10 comes back
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], kind("fold"));
    let before = game.table.ledger().entries().len();
    act(&mut game, order[1], kind("fold"));
    assert_eq!(
        entries_since(&game, before),
        [refund(order[2], 10), win(order[2], 20)]
    );
    assert_eq!(game.stack_of(order[2]), 2010);
}
