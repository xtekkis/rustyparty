// Winning the pot when everyone else folds, and showing the cards if you like
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};
use std::collections::HashSet;

fn act(game: &mut DeadMansHand, player: PlayerId, action: Value) {
    send(game, player, action).unwrap();
}

fn fold() -> Value {
    json!({ "kind": "fold" })
}

#[test]
fn the_big_blind_takes_the_blinds_when_everyone_folds() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], fold());
    act(&mut game, order[1], fold());
    assert_eq!(game.table.pot(), 0);
    // Their own 20 back, and the small blind's 10
    assert_eq!(game.stack_of(order[2]), 2010);
    assert_eq!(game.stack_of(order[1]), 1990);
    assert_eq!(game.stack_of(order[0]), 2000);
    // Half their blind back, since only 10 of it was matched, and the 20 that was bet
    let entries = game.table.ledger().entries();
    let refund = Entry {
        reason: Reason::Refund { to: order[2] },
        chips: 10,
    };
    let win = Entry {
        reason: Reason::Win { to: order[2] },
        chips: 20,
    };
    assert_eq!(entries[entries.len() - 2..], [refund, win]);
    assert!(game.table.chips_add_up());
}

#[test]
fn a_raise_nobody_calls_takes_the_pot() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    act(&mut game, order[3], json!({ "kind": "raise", "to": 300 }));
    for seat in [0, 1, 2] {
        act(&mut game, order[seat], fold());
    }
    assert_eq!(game.stack_of(order[3]), 2030);
    assert_eq!(game.turn, None);
}

#[test]
fn heads_up_a_fold_gives_the_other_player_the_pot() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    act(&mut game, order[0], fold());
    assert_eq!(game.stack_of(order[0]), 1990);
    assert_eq!(game.stack_of(order[1]), 2010);
}

#[test]
fn bets_from_every_round_go_to_the_winner() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // 20 each before the flop
    act(&mut game, order[0], json!({ "kind": "call" }));
    act(&mut game, order[1], json!({ "kind": "call" }));
    act(&mut game, order[2], json!({ "kind": "check" }));
    // A bet of 100 on the flop, called once, then a fold
    act(&mut game, order[1], json!({ "kind": "raise", "to": 100 }));
    act(&mut game, order[2], json!({ "kind": "call" }));
    act(&mut game, order[0], fold());
    assert_eq!(game.table.pot(), 260);
    // On the turn the small blind bets and the big blind folds
    act(&mut game, order[1], json!({ "kind": "raise", "to": 200 }));
    act(&mut game, order[2], fold());
    assert_eq!(game.board.len(), 4, "no river without a contest");
    // They put in 320 and take 460: their own, the big blind's 120 and the button's 20
    assert_eq!(game.stack_of(order[1]), 2140);
    assert!(game.table.chips_add_up());
}

fn show(game: &mut DeadMansHand, player: PlayerId) -> Result<(), GameError> {
    send(game, player, json!({ "kind": "show" }))
}

#[test]
fn the_winner_keeps_their_cards_hidden_unless_they_show_them() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], fold());
    act(&mut game, order[1], fold());
    assert!(game.shown.is_empty());
    show(&mut game, order[2]).unwrap();
    assert_eq!(game.shown, HashSet::from([order[2]]));
    // A second tap changes nothing
    show(&mut game, order[2]).unwrap();
    assert_eq!(game.shown.len(), 1);
}

#[test]
fn nobody_else_can_show() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], fold());
    act(&mut game, order[1], fold());
    for player in [order[0], order[1], 9] {
        let error = show(&mut game, player).unwrap_err();
        assert_eq!(error.code, "cannot_show", "player {player}");
    }
    assert!(game.shown.is_empty());
}

#[test]
fn nobody_can_show_while_the_hand_is_on() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    assert_eq!(show(&mut game, first).unwrap_err().code, "cannot_show");
}

#[test]
fn shown_cards_are_hidden_again_next_hand() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    act(&mut game, order[0], fold());
    show(&mut game, order[1]).unwrap();
    game.start_hand();
    assert!(game.shown.is_empty());
    assert_eq!(show(&mut game, order[1]).unwrap_err().code, "cannot_show");
}
