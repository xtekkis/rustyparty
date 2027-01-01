// Coming back from the dead: 75% for a right call, 50% for a wrong one, and everyone at once
// when fewer than two players have chips
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

// Everyone who owes folds and the rest check, so the big blind takes the pot
fn fold_round(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, if owes { "fold" } else { "check" });
    }
}

// Hands every chip this player has to another, so they stay on the table
fn give_away(game: &mut DeadMansHand, from: PlayerId, to: PlayerId) {
    let stack = game.stack_of(from);
    game.table
        .move_chips(Reason::Gift { from, to }, stack)
        .unwrap();
}

fn side_bet(game: &mut DeadMansHand, player: PlayerId, pick: PlayerId) {
    send(game, player, json!({ "kind": "side_bet", "pick": pick })).unwrap();
}
// Four players where the button has handed every chip to someone else and gone broke at the
// end of the first hand. The chips stay on the table, so the average is still 2,000
fn with_the_button_dead() -> (DeadMansHand, PlayerId) {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    give_away(&mut game, order[0], order[2]);
    fold_round(&mut game);
    assert!(game.dead.contains(&order[0]));
    (game, order[0])
}

fn big_blind(game: &DeadMansHand) -> PlayerId {
    game.players_from_the_button()[1]
}

#[test]
fn a_right_call_comes_back_with_75_percent_of_the_table_average() {
    let (mut game, dead) = with_the_button_dead();
    game.start_hand();
    let pick = big_blind(&game);
    side_bet(&mut game, dead, pick);
    fold_round(&mut game);
    assert_eq!(game.stack_of(dead), 1500);
    assert!(!game.dead.contains(&dead));
    let comeback = Entry {
        reason: Reason::Comeback { to: dead },
        chips: 1500,
    };
    assert!(game.table.ledger().entries().contains(&comeback));
    assert!(game.table.chips_add_up());
}

#[test]
fn the_comeback_is_in_everyone_s_view_until_the_next_hand() {
    let (mut game, dead) = with_the_button_dead();
    game.start_hand();
    let pick = big_blind(&game);
    side_bet(&mut game, dead, pick);
    fold_round(&mut game);
    let expected = json!([{ "player": dead, "called_it": true, "chips": 1500 }]);
    assert_eq!(game.view_for(pick)["comebacks"], expected);
    game.start_hand();
    assert_eq!(game.view_for(pick)["comebacks"], json!([]));
}

#[test]
fn back_from_the_dead_they_are_dealt_in_at_the_next_hand() {
    let (mut game, dead) = with_the_button_dead();
    game.start_hand();
    let pick = big_blind(&game);
    side_bet(&mut game, dead, pick);
    fold_round(&mut game);
    game.start_hand();
    assert!(game.hole_cards.contains_key(&dead));
}

#[test]
fn a_share_of_a_split_pot_counts_as_right() {
    let (mut game, dead) = with_the_button_dead();
    game.start_hand();
    let players = game.players_from_the_button();
    // A straight to the ace on the board: everyone still in shares the pot
    let board = "10h Jd Qc Ks Ac".split_whitespace();
    game.board = board.map(|code| code.parse().unwrap()).collect();
    side_bet(&mut game, dead, players[2]);
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(&mut game, player, if owes { "call" } else { "check" });
    }
    assert_eq!(game.stack_of(dead), 1500);
}

#[test]
fn a_wrong_call_comes_back_with_50_percent() {
    let (mut game, dead) = with_the_button_dead();
    game.start_hand();
    // Someone who folds
    let pick = game.players_from_the_button()[0];
    side_bet(&mut game, dead, pick);
    fold_round(&mut game);
    assert_eq!(game.stack_of(dead), 1000);
    assert!(!game.dead.contains(&dead));
    let expected = json!([{ "player": dead, "called_it": false, "chips": 1000 }]);
    assert_eq!(game.view_for(pick)["comebacks"], expected);
    assert!(game.table.chips_add_up());
    // They're dealt in at the next hand too
    game.start_hand();
    assert!(game.hole_cards.contains_key(&dead));
}

#[test]
fn a_right_call_and_a_wrong_one_at_the_same_time() {
    let mut game = started_game(&[4, 1, 7, 2, 9]);
    let order = from_the_button(&game);
    for seat in [0, 4] {
        give_away(&mut game, order[seat], order[2]);
    }
    fold_round(&mut game);
    game.start_hand();
    let players = game.players_from_the_button();
    side_bet(&mut game, order[0], players[1]);
    side_bet(&mut game, order[4], players[0]);
    fold_round(&mut game);
    assert_eq!(game.stack_of(order[0]), 1500);
    assert_eq!(game.stack_of(order[4]), 1000);
}

#[test]
fn no_pick_no_comeback() {
    let (mut game, dead) = with_the_button_dead();
    game.start_hand();
    fold_round(&mut game);
    assert_eq!(game.stack_of(dead), 0);
    assert!(game.dead.contains(&dead));
}

#[test]
fn everyone_who_called_it_gets_the_same_75_percent() {
    let mut game = started_game(&[4, 1, 7, 2, 9]);
    let order = from_the_button(&game);
    // The button and the last seat hand their chips over and go broke
    for seat in [0, 4] {
        give_away(&mut game, order[seat], order[2]);
    }
    fold_round(&mut game);
    game.start_hand();
    let pick = big_blind(&game);
    for seat in [0, 4] {
        side_bet(&mut game, order[seat], pick);
    }
    fold_round(&mut game);
    // Worked out once, before either came back: 10,000 over five seats is 2,000
    assert_eq!(game.stack_of(order[0]), 1500);
    assert_eq!(game.stack_of(order[4]), 1500);
}

// Known hole cards and all five shared cards, so the hand goes straight to the showdown once
// its betting is over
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

#[test]
fn heads_up_the_loser_comes_back_at_once_with_75_percent() {
    let mut game = started_game(&[4, 1]);
    let order = from_the_button(&game);
    deal(
        &mut game,
        &[(order[0], "2c 3d"), (order[1], "Ah As")],
        "Kd 9s 7h 4c Jd",
    );
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "call");
    // 4,000 over two seats is 2,000, and 75% of that
    assert_eq!(game.stack_of(order[0]), 1500);
    assert!(game.dead.is_empty());
    let expected = json!([{ "player": order[0], "called_it": null, "chips": 1500 }]);
    assert_eq!(game.view_for(order[0])["comebacks"], expected);
    game.start_hand();
    assert!(game.hand_running);
    assert!(game.hole_cards.contains_key(&order[0]));
}

#[test]
fn two_going_broke_in_one_hand_both_come_back_when_one_is_left_with_chips() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    deal(
        &mut game,
        &[
            (order[0], "2c 3d"),
            (order[1], "5c 6d"),
            (order[2], "Ah As"),
        ],
        "Kd 9s 7h 4c Jd",
    );
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "all_in");
    act(&mut game, order[2], "call");
    // 6,000 over three seats is 2,000
    assert_eq!(game.stack_of(order[0]), 1500);
    assert_eq!(game.stack_of(order[1]), 1500);
    assert!(game.table.chips_add_up());
}

#[test]
fn with_two_players_still_holding_chips_the_broke_one_stays_dead() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    deal(
        &mut game,
        &[(order[0], "2c 3d"), (order[2], "Ah As")],
        "Kd 9s 7h 4c Jd",
    );
    act(&mut game, order[0], "all_in");
    act(&mut game, order[1], "fold");
    act(&mut game, order[2], "call");
    assert_eq!(game.stack_of(order[0]), 0);
    assert!(game.dead.contains(&order[0]));
    assert!(game.comebacks.is_empty());
}
