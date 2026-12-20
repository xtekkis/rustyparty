// Moving chips between stacks and the pot
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::{Chips, MoveError};

// Player 1's stack, player 2's stack and the pot
fn chips_at(table: &Table) -> (Chips, Chips, Chips) {
    let seats = table.seats();
    (seats[0].stack(), seats[1].stack(), table.pot())
}

#[test]
fn every_move_changes_the_stacks_and_the_pot() {
    let mut table = started_game(&[1, 2]).table;
    let moves = [
        (Reason::Blind { from: 1 }, 10, (1990, 2000, 10)),
        (Reason::Bet { from: 2 }, 50, (1990, 1950, 60)),
        (Reason::Refund { to: 2 }, 40, (1990, 1990, 20)),
        (Reason::Win { to: 1 }, 20, (2010, 1990, 0)),
        (Reason::Gift { from: 1, to: 2 }, 500, (1510, 2490, 0)),
        (Reason::Leave { from: 1 }, 1510, (0, 2490, 0)),
        (Reason::Comeback { to: 1 }, 900, (900, 2490, 0)),
        (Reason::Join { to: 1 }, 100, (1000, 2490, 0)),
    ];
    for (reason, chips, after) in moves {
        table.move_chips(reason, chips).unwrap();
        assert_eq!(chips_at(&table), after, "{reason:?}");
        let last = table.ledger().entries().last().unwrap();
        assert_eq!((last.reason, last.chips), (reason, chips));
        assert!(table.chips_add_up(), "{reason:?}");
    }
}

#[test]
fn a_whole_stack_can_go_in() {
    let mut table = started_game(&[1, 2]).table;
    table.move_chips(Reason::Bet { from: 1 }, 2000).unwrap();
    assert_eq!(chips_at(&table), (0, 2000, 2000));
}

#[test]
fn a_move_that_cant_be_done_changes_nothing() {
    let mut table = started_game(&[1, 2]).table;
    let moves = [
        (Reason::Bet { from: 1 }, 2001, MoveError::NotEnoughChips),
        (Reason::Win { to: 1 }, 1, MoveError::NotEnoughChips),
        (Reason::Bet { from: 3 }, 10, MoveError::NoSeat),
        // Player 1 keeps their chips when nobody is there to get them
        (Reason::Gift { from: 1, to: 3 }, 10, MoveError::NoSeat),
    ];
    let entries = table.ledger().entries().len();
    for (reason, chips, error) in moves {
        assert_eq!(table.move_chips(reason, chips), Err(error), "{reason:?}");
        assert_eq!(chips_at(&table), (2000, 2000, 0), "{reason:?}");
        assert_eq!(table.ledger().entries().len(), entries, "{reason:?}");
    }
}

#[test]
fn a_lost_chip_is_noticed() {
    let mut table = started_game(&[1, 2]).table;
    assert!(table.chips_add_up());
    table.lose_chips(1);
    assert!(!table.chips_add_up());
}

// Something that happens in a game
type Event = fn(&mut DeadMansHand);

#[test]
fn the_chips_are_checked_after_everything_that_happens() {
    let events: [(&str, Event); 4] = [
        ("an action", |game| {
            let action = json!({ "kind": "dance" });
            let result = game.handle_action(1, action, &mut GameCtx::default());
            assert_eq!(result.unwrap_err().code, "unknown_action");
        }),
        ("a timer", |game| {
            game.handle_timer(1, &mut GameCtx::default());
        }),
        ("a late joiner", |game| {
            game.player_joined(3, &mut GameCtx::default());
        }),
        ("someone leaving", |game| {
            game.player_left(2, &mut GameCtx::default());
        }),
    ];
    for (name, event) in events {
        let mut game = started_game(&[1, 2]);
        event(&mut game);
        assert!(!game.chips_are_off, "{name}");

        let mut game = started_game(&[1, 2]);
        game.table.lose_chips(1);
        event(&mut game);
        assert!(game.chips_are_off, "{name}");
    }
}
