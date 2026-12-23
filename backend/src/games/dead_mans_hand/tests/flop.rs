// The flop
use super::*;
use std::collections::HashSet;

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

// Everyone calls the big blind, and the big blind checks
fn to_the_flop(game: &mut DeadMansHand) {
    while game.board.is_empty() {
        let player = game.turn.expect("someone to act");
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, if owes { "call" } else { "check" });
    }
}

#[test]
fn no_shared_cards_before_the_flop() {
    let game = started_game(&[4, 1, 7]);
    assert!(game.board.is_empty());
}

#[test]
fn three_cards_come_out_when_the_first_round_ends() {
    for players in [vec![4, 1], vec![4, 1, 7], (1..=10).collect()] {
        let mut game = started_game(&players);
        to_the_flop(&mut game);
        assert_eq!(game.board.len(), 3, "{} players", players.len());
        assert_eq!(game.deck.len(), 52 - players.len() * 2 - 3);
    }
}

#[test]
fn the_flop_shares_no_card_with_anyone_s_hand() {
    let mut game = started_game(&(1..=10).collect::<Vec<_>>());
    to_the_flop(&mut game);
    let mut seen: HashSet<Card> = game.hole_cards.values().flatten().copied().collect();
    for card in &game.board {
        assert!(seen.insert(*card), "{card} was dealt twice");
    }
}

#[test]
fn the_flop_starts_a_fresh_betting_round() {
    let mut game = started_game(&[4, 1, 7]);
    to_the_flop(&mut game);
    assert!(game.round_bets.is_empty());
    assert!(game.acted.is_empty());
    assert_eq!((game.bet_to_match, game.min_raise), (0, 20));
    assert_eq!(game.table.pot(), 60);
}

#[test]
fn no_flop_when_everyone_else_folds() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    assert!(game.board.is_empty());
}

#[test]
fn the_next_hand_clears_the_board() {
    let mut game = started_game(&[4, 1, 7]);
    to_the_flop(&mut game);
    game.start_hand();
    assert!(game.board.is_empty());
}
