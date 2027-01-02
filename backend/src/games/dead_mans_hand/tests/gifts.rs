// Giving chips between hands
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};
use crate::games::dead_mans_hand::state::Chips;

fn give(
    game: &mut DeadMansHand,
    from: PlayerId,
    to: PlayerId,
    chips: Chips,
) -> Result<(), &'static str> {
    let action = json!({ "kind": "give", "to": to, "chips": chips });
    send(game, from, action).map_err(|error| error.code)
}

// A game between hands: everyone folded to the big blind
fn between_hands() -> DeadMansHand {
    let mut game = started_game(&[4, 1, 7]);
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        let kind = if owes { "fold" } else { "check" };
        send(&mut game, player, json!({ "kind": kind })).unwrap();
    }
    game
}

#[test]
fn a_gift_between_hands_goes_through_at_once() {
    let mut game = between_hands();
    let (before_4, before_1) = (game.stack_of(4), game.stack_of(1));
    give(&mut game, 4, 1, 500).unwrap();
    assert_eq!(game.stack_of(4), before_4 - 500);
    assert_eq!(game.stack_of(1), before_1 + 500);
    let gift = Entry {
        reason: Reason::Gift { from: 4, to: 1 },
        chips: 500,
    };
    assert_eq!(game.table.ledger().entries().last(), Some(&gift));
    assert!(game.table.chips_add_up());
}

#[test]
fn a_gift_has_to_go_to_someone_else_at_the_table() {
    let mut game = between_hands();
    assert_eq!(give(&mut game, 4, 4, 100), Err("bad_gift"));
    assert_eq!(give(&mut game, 4, 9, 100), Err("bad_gift"));
    // A watcher has no chips to give
    game.player_joined(9, &mut GameCtx::default());
    assert_eq!(give(&mut game, 9, 4, 100), Err("not_seated"));
}

#[test]
fn a_gift_is_at_least_1_chip_and_no_more_than_the_giver_has() {
    let mut game = between_hands();
    assert_eq!(give(&mut game, 4, 1, 0), Err("not_enough_chips"));
    let stack = game.stack_of(4);
    assert_eq!(give(&mut game, 4, 1, stack + 1), Err("not_enough_chips"));
    assert_eq!(game.stack_of(4), stack);
    give(&mut game, 4, 1, 1).unwrap();
}

#[test]
fn a_broke_player_can_be_given_chips() {
    let mut game = between_hands();
    let stack = game.stack_of(7);
    game.table
        .move_chips(Reason::Gift { from: 7, to: 4 }, stack)
        .unwrap();
    give(&mut game, 4, 7, 300).unwrap();
    assert_eq!(game.stack_of(7), 300);
}

#[test]
fn giving_everything_away_is_going_broke() {
    let mut game = started_game(&[4, 1, 7, 2]);
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        let kind = if owes { "fold" } else { "check" };
        send(&mut game, player, json!({ "kind": kind })).unwrap();
    }
    let stack = game.stack_of(4);
    give(&mut game, 4, 1, stack).unwrap();
    assert!(game.dead.contains(&4));
    game.start_hand();
    assert!(!game.hole_cards.contains_key(&4));
}

#[test]
fn giving_during_a_hand_waits_for_now() {
    // Held until the hand ends is the next step
    let mut game = started_game(&[4, 1, 7]);
    assert_eq!(give(&mut game, 4, 1, 100), Err("hand_running"));
}
