// A double tap only acts once, for every kind of action
use super::*;
use crate::games::dead_mans_hand::state::Chips;

// Everything an action could change
#[derive(Debug, PartialEq)]
struct Snapshot {
    entries: usize,
    stacks: Vec<Chips>,
    pot: Chips,
    turn: Option<PlayerId>,
    board: usize,
    folded: usize,
    shown: usize,
    bet_to_match: Chips,
}

fn snapshot(game: &DeadMansHand) -> Snapshot {
    Snapshot {
        entries: game.table.ledger().entries().len(),
        stacks: game.table.seats().iter().map(|seat| seat.stack()).collect(),
        pot: game.table.pot(),
        turn: game.turn,
        board: game.board.len(),
        folded: game.folded.len(),
        shown: game.shown.len(),
        bet_to_match: game.bet_to_match,
    }
}

// The same action sent twice with one new id: the second must change nothing
fn tap_twice(game: &mut DeadMansHand, player: PlayerId, action: Value) {
    let action = with_id(action);
    let first = game.handle_action(player, action.clone(), &mut GameCtx::default());
    assert_eq!(first, Ok(()), "{action}");
    let after_one = snapshot(game);
    let second = game.handle_action(player, action.clone(), &mut GameCtx::default());
    assert_eq!(second, Ok(()), "{action}");
    assert_eq!(snapshot(game), after_one, "{action} acted twice");
    assert!(game.table.chips_add_up());
}

#[test]
fn a_double_tapped_call_raise_and_all_in_each_cost_chips_once() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    tap_twice(&mut game, order[3], json!({ "kind": "call" }));
    tap_twice(&mut game, order[0], json!({ "kind": "raise", "to": 100 }));
    tap_twice(&mut game, order[1], json!({ "kind": "all_in" }));
    assert_eq!(game.bet_of(order[3]), 20);
    assert_eq!(game.bet_of(order[0]), 100);
    assert_eq!(game.bet_of(order[1]), 2000);
}

#[test]
fn a_double_tapped_fold_and_check_act_once() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    tap_twice(&mut game, order[0], json!({ "kind": "call" }));
    tap_twice(&mut game, order[1], json!({ "kind": "call" }));
    // The big blind's check ends the round, the second must not check on the flop
    tap_twice(&mut game, order[2], json!({ "kind": "check" }));
    assert_eq!(game.turn, Some(order[1]));
    tap_twice(&mut game, order[1], json!({ "kind": "fold" }));
    assert_eq!(game.folded.len(), 1);
}

#[test]
fn a_double_tapped_show_shows_once() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    tap_twice(&mut game, order[0], json!({ "kind": "fold" }));
    tap_twice(&mut game, order[1], json!({ "kind": "show" }));
    assert_eq!(game.shown.len(), 1);
}

#[test]
fn a_resend_after_someone_else_acted_changes_nothing() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    let raise = json!({ "kind": "raise", "to": 100, "action_id": "the-tap" });
    game.handle_action(order[0], raise.clone(), &mut GameCtx::default())
        .unwrap();
    send(&mut game, order[1], json!({ "kind": "call" })).unwrap();
    // The button's phone reconnects and sends its raise again
    let before = snapshot(&game);
    game.handle_action(order[0], raise, &mut GameCtx::default())
        .unwrap();
    assert_eq!(snapshot(&game), before);
    assert_eq!(game.turn, Some(order[2]));
}

#[test]
fn the_same_tap_is_still_recognised_a_hand_later() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    let fold = json!({ "kind": "fold", "action_id": "the-tap" });
    game.handle_action(order[0], fold.clone(), &mut GameCtx::default())
        .unwrap();
    game.start_hand();
    // In the new hand it may be their turn again, but an old tap arriving late does nothing
    let before = snapshot(&game);
    game.handle_action(order[0], fold, &mut GameCtx::default())
        .unwrap();
    assert_eq!(snapshot(&game), before);
}
