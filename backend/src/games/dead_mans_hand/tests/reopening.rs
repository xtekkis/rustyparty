// A short all-in doesn't reopen the betting, and nobody raises when nobody could answer
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::Chips;

fn act(game: &mut DeadMansHand, player: PlayerId, action: Value) -> Result<(), &'static str> {
    send(game, player, action).map_err(|error| error.code)
}

fn call() -> Value {
    json!({ "kind": "call" })
}

fn raise_to(to: Chips) -> Value {
    json!({ "kind": "raise", "to": to })
}

fn all_in() -> Value {
    json!({ "kind": "all_in" })
}

// Takes chips off a player, as if they'd lost them earlier
fn leave_with(game: &mut DeadMansHand, player: PlayerId, chips: Chips) {
    let extra = game.stack_of(player) - chips;
    game.table
        .move_chips(Reason::Leave { from: player }, extra)
        .unwrap();
}

// Four players: the button raises to 100, the small blind has 150 and goes all in, 50 short
// of a full raise. The big blind and the last seat haven't acted, the button has
fn after_a_short_all_in() -> (DeadMansHand, Vec<PlayerId>) {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    act(&mut game, order[3], call()).unwrap();
    act(&mut game, order[0], raise_to(100)).unwrap();
    leave_with(&mut game, order[1], 140);
    act(&mut game, order[1], all_in()).unwrap();
    (game, order)
}

#[test]
fn players_who_havent_acted_can_still_raise() {
    let (mut game, order) = after_a_short_all_in();
    assert_eq!(game.turn, Some(order[2]));
    act(&mut game, order[2], raise_to(300)).unwrap();
}

#[test]
fn players_who_acted_before_a_short_all_in_can_only_call_or_fold() {
    let (mut game, order) = after_a_short_all_in();
    act(&mut game, order[2], call()).unwrap();
    // The last seat called 20 before the raise, so the raise reopened it for them
    act(&mut game, order[3], call()).unwrap();
    // The button raised before the all-in. Only 50 more came, so they can't raise again
    assert_eq!(game.turn, Some(order[0]));
    assert!(!game.may_raise(order[0]));
    assert_eq!(act(&mut game, order[0], raise_to(400)), Err("cannot_raise"));
    assert_eq!(act(&mut game, order[0], all_in()), Err("cannot_raise"));
    assert_eq!(game.stack_of(order[0]), 1900);
    act(&mut game, order[0], call()).unwrap();
    assert_eq!(game.stack_of(order[0]), 1850);
}

#[test]
fn a_full_raise_reopens_the_betting() {
    let (mut game, order) = after_a_short_all_in();
    act(&mut game, order[2], raise_to(300)).unwrap();
    act(&mut game, order[3], call()).unwrap();
    // The button acted before, but a full raise came since
    assert!(game.may_raise(order[0]));
    act(&mut game, order[0], raise_to(600)).unwrap();
}

#[test]
fn a_full_all_in_reopens_the_betting_too() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], call()).unwrap();
    // 300 in all, up 280 from the big blind
    leave_with(&mut game, order[1], 290);
    act(&mut game, order[1], all_in()).unwrap();
    act(&mut game, order[2], call()).unwrap();
    assert!(game.may_raise(order[0]));
}

#[test]
fn the_big_blind_can_raise_when_everyone_just_called() {
    // Their blind wasn't a turn, so the betting is still open to them
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], call()).unwrap();
    act(&mut game, order[1], call()).unwrap();
    act(&mut game, order[2], raise_to(60)).unwrap();
}

#[test]
fn nobody_raises_when_everyone_else_is_all_in() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], all_in()).unwrap();
    act(&mut game, order[1], json!({ "kind": "fold" })).unwrap();
    // Only the big blind is left, and nobody could answer a raise from them
    assert!(!game.may_raise(order[2]));
    let result = act(&mut game, order[2], raise_to(4000));
    assert_eq!(result, Err("cannot_raise"));
    // Calling is fine
    act(&mut game, order[2], call()).unwrap();
}
