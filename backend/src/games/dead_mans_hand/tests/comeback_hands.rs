// Comebacks and the all-broke case through whole hands
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::Chips;

fn act(game: &mut DeadMansHand, player: PlayerId, action: Value) {
    send(game, player, action).unwrap();
}

fn kind(name: &str) -> Value {
    json!({ "kind": name })
}

fn side_bet(game: &mut DeadMansHand, player: PlayerId, pick: PlayerId) {
    act(game, player, json!({ "kind": "side_bet", "pick": pick }));
}

// Everyone who owes folds and the rest check
fn fold_round(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, kind(if owes { "fold" } else { "check" }));
    }
}

// Everyone who owes calls and the rest check
fn call_round(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, kind(if owes { "call" } else { "check" }));
    }
}

// Hands every chip this player has to another, so they stay on the table
fn give_away(game: &mut DeadMansHand, from: PlayerId, to: PlayerId) {
    let stack = game.stack_of(from);
    game.table
        .move_chips(Reason::Gift { from, to }, stack)
        .unwrap();
}

// Known hole cards, and all five shared cards
fn deal(game: &mut DeadMansHand, hands: &[(PlayerId, &str)], board: &str) {
    let cards = |codes: &str| -> Vec<Card> {
        codes
            .split_whitespace()
            .map(|code| code.parse().unwrap())
            .collect()
    };
    for &(player, hole) in hands {
        game.hole_cards
            .insert(player, cards(hole).try_into().unwrap());
    }
    game.board = cards(board);
}

// A game where this seat, counted from the button, went broke in the first hand. The chips
// stay on the table, so the average stays 2,000
fn with_a_dead_player(players: &[PlayerId], seat: usize) -> (DeadMansHand, PlayerId) {
    let mut game = started_game(players);
    let order = from_the_button(&game);
    let dead = order[seat];
    give_away(&mut game, dead, order[(seat + 2) % order.len()]);
    fold_round(&mut game);
    assert!(game.dead.contains(&dead));
    (game, dead)
}

fn comeback_of(game: &DeadMansHand, player: PlayerId) -> Option<(Option<bool>, Chips)> {
    let mut comebacks = game.comebacks.iter();
    let comeback = comebacks.find(|comeback| comeback.player == player)?;
    Some((comeback.called_it, comeback.chips))
}

#[test]
fn a_pick_who_leaves_mid_hand_is_a_wrong_call() {
    let (mut game, dead) = with_a_dead_player(&[4, 1, 7, 2], 0);
    game.start_hand();
    let players = game.players_from_the_button();
    side_bet(&mut game, dead, players[2]);
    game.player_left(players[2], &mut GameCtx::default());
    fold_round(&mut game);
    assert_eq!(comeback_of(&game, dead), Some((Some(false), 1000)));
    assert!(game.table.chips_add_up());
}

#[test]
fn a_pick_who_only_wins_a_side_pot_is_a_right_call() {
    let (mut game, dead) = with_a_dead_player(&[4, 1, 7, 2, 9], 0);
    game.start_hand();
    // The small blind, the big blind, the first to act and the button
    let players = game.players_from_the_button();
    // The first to act has 100 and the best hand, so takes the main pot. The small blind has
    // the next best and takes the side pot
    let short = players[2];
    let extra = game.stack_of(short) - 100;
    game.table
        .move_chips(Reason::Leave { from: short }, extra)
        .unwrap();
    deal(
        &mut game,
        &[
            (players[2], "Ad As"),
            (players[0], "Kd Ks"),
            (players[1], "Qd Qs"),
            (players[3], "3d 5h"),
        ],
        "2c 7d 9h Jc 4s",
    );
    side_bet(&mut game, dead, players[0]);
    act(&mut game, short, kind("all_in"));
    act(&mut game, players[3], json!({ "kind": "raise", "to": 300 }));
    call_round(&mut game);
    // The aces won the main pot, and the kings only the side pot
    assert!(game.pot_winners.contains(&short));
    assert!(game.pot_winners.contains(&players[0]));
    let (called_it, _) = comeback_of(&game, dead).unwrap();
    assert_eq!(called_it, Some(true));
}

#[test]
fn no_pick_for_two_hands_then_a_pick_brings_them_back() {
    let (mut game, dead) = with_a_dead_player(&[4, 1, 7], 0);
    for _ in 0..2 {
        game.start_hand();
        fold_round(&mut game);
        assert!(game.dead.contains(&dead));
        assert!(game.comebacks.is_empty());
    }
    // Picked between hands, so it counts for the next one
    let next = game
        .table
        .seats()
        .iter()
        .map(|seat| seat.player)
        .find(|&player| player != dead)
        .unwrap();
    side_bet(&mut game, dead, next);
    game.start_hand();
    fold_round(&mut game);
    assert!(!game.dead.contains(&dead));
    assert!(comeback_of(&game, dead).is_some());
}

#[test]
fn someone_waiting_without_a_pick_comes_back_with_the_rest_when_all_are_broke() {
    let (mut game, waiting) = with_a_dead_player(&[4, 1, 7], 0);
    game.start_hand();
    let players = game.players_from_the_button();
    // The two left play heads-up, and the smaller stack loses everything to aces
    let (loser, winner) = if game.stack_of(players[0]) < game.stack_of(players[1]) {
        (players[0], players[1])
    } else {
        (players[1], players[0])
    };
    deal(
        &mut game,
        &[(loser, "2c 3d"), (winner, "Ah As")],
        "Kd 9s 7h 4c Jd",
    );
    let first = game.turn.unwrap();
    act(&mut game, first, kind("all_in"));
    if let Some(player) = game.turn {
        act(&mut game, player, kind("call"));
    }
    assert_eq!(game.stack_of(loser), 1500);
    assert_eq!(comeback_of(&game, waiting), Some((None, 1500)));
    assert!(game.dead.is_empty());
    assert!(game.table.chips_add_up());
}

#[test]
fn every_chip_a_comeback_adds_is_in_the_ledger() {
    let (mut game, dead) = with_a_dead_player(&[4, 1, 7, 2], 0);
    game.start_hand();
    let pick = game.players_from_the_button()[1];
    side_bet(&mut game, dead, pick);
    fold_round(&mut game);
    let added: Chips = game
        .table
        .ledger()
        .entries()
        .iter()
        .filter(|entry| matches!(entry.reason, Reason::Comeback { .. }))
        .map(|entry| entry.chips)
        .sum();
    assert_eq!(added, 1500);
    assert!(game.table.chips_add_up());
}
