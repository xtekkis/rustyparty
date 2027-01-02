// Giving chips: at once between hands, held until the end of a hand during one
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

// Everyone who owes folds and the rest check, which ends the hand
fn fold_round(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        let kind = if owes { "fold" } else { "check" };
        send(game, player, json!({ "kind": kind })).unwrap();
    }
}

#[test]
fn a_gift_during_a_hand_waits_for_the_hand_to_end() {
    let mut game = started_game(&[4, 1, 7]);
    let (before_4, before_1) = (game.stack_of(4), game.stack_of(1));
    give(&mut game, 4, 1, 100).unwrap();
    // Nothing moves yet
    assert_eq!(game.stack_of(4), before_4);
    assert_eq!(game.stack_of(1), before_1);
    fold_round(&mut game);
    let gift = Entry {
        reason: Reason::Gift { from: 4, to: 1 },
        chips: 100,
    };
    assert!(game.table.ledger().entries().contains(&gift));
    assert!(game.held_gifts.is_empty());
    assert!(game.table.chips_add_up());
}

#[test]
fn a_held_gift_comes_from_the_stack_after_the_pot_is_paid() {
    // The big blind gives away more than they have before the hand is won, counting on the pot
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    let big_blind = order[2];
    let stack = game.stack_of(big_blind);
    give(&mut game, big_blind, order[0], stack).unwrap();
    fold_round(&mut game);
    // They won the blinds, so they keep what came in after the gift went out
    assert_eq!(game.stack_of(big_blind), 30);
}

#[test]
fn held_gifts_go_through_in_the_order_they_were_made() {
    let mut game = started_game(&[4, 1, 7]);
    give(&mut game, 4, 1, 100).unwrap();
    give(&mut game, 1, 7, 50).unwrap();
    give(&mut game, 4, 7, 25).unwrap();
    let before = game.table.ledger().entries().len();
    fold_round(&mut game);
    let gifts: Vec<(PlayerId, PlayerId, Chips)> = game.table.ledger().entries()[before..]
        .iter()
        .filter_map(|entry| match entry.reason {
            Reason::Gift { from, to } => Some((from, to, entry.chips)),
            _ => None,
        })
        .collect();
    assert_eq!(gifts, [(4, 1, 100), (1, 7, 50), (4, 7, 25)]);
}

#[test]
fn a_held_gift_to_or_from_someone_who_left_is_dropped() {
    let mut game = started_game(&[4, 1, 7, 2]);
    give(&mut game, 4, 2, 100).unwrap();
    give(&mut game, 7, 1, 100).unwrap();
    game.player_left(2, &mut GameCtx::default());
    game.player_left(7, &mut GameCtx::default());
    assert!(game.held_gifts.is_empty());
    fold_round(&mut game);
    assert!(game.table.chips_add_up());
}

#[test]
fn chips_in_the_pot_can_t_be_given() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The big blind has 1,980 in front of them and 20 in the pot
    let error = give(&mut game, order[2], order[0], 2000);
    assert_eq!(error, Err("not_enough_chips"));
}
