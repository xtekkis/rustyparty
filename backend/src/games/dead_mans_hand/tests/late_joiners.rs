// Late joiners watch the table, then take a seat with Join table
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};

fn join(game: &mut DeadMansHand, player: PlayerId) {
    game.player_joined(player, &mut GameCtx::default());
}

#[test]
fn someone_joining_mid_game_watches() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 9);
    assert!(game.watching.contains(&9));
    let view = game.view_for(9);
    assert_eq!(view["watching"], true);
    assert_eq!(view["your_cards"], Value::Null);
    // They see the same table as everyone
    assert_eq!(view["seats"], game.view_for(4)["seats"]);
}

#[test]
fn seated_players_are_not_watching() {
    let game = started_game(&[4, 1, 7]);
    assert_eq!(game.view_for(4)["watching"], false);
}

#[test]
fn watchers_are_not_dealt_in() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 9);
    while let Some(player) = game.turn {
        send(&mut game, player, json!({ "kind": "fold" })).unwrap();
    }
    game.start_hand();
    assert!(!game.hole_cards.contains_key(&9));
    assert_eq!(game.table.seats().len(), 3);
}

#[test]
fn a_watcher_who_leaves_is_forgotten() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 9);
    game.player_left(9, &mut GameCtx::default());
    assert!(game.watching.is_empty());
    assert!(!game.is_finished());
}

#[test]
fn a_seated_player_joining_again_is_not_a_watcher() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 4);
    assert!(game.watching.is_empty());
}

fn join_table(game: &mut DeadMansHand, player: PlayerId) -> Result<(), &'static str> {
    send(game, player, json!({ "kind": "join" })).map_err(|error| error.code)
}

// Plays out the hand in progress, everyone folding to the big blind
fn finish_hand(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        let kind = if owes { "fold" } else { "check" };
        send(game, player, json!({ "kind": kind })).unwrap();
    }
}

#[test]
fn join_table_seats_them_at_the_next_hand_with_75_percent() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 9);
    join_table(&mut game, 9).unwrap();
    // Not in the hand being played
    assert_eq!(game.view_for(9)["joining"], true);
    assert!(!game.hole_cards.contains_key(&9));
    finish_hand(&mut game);
    game.start_hand();
    assert_eq!(game.table.seats().len(), 4);
    assert!(game.hole_cards.contains_key(&9));
    assert!(!game.watching.contains(&9));
    // 6,000 over three seats is 2,000, and 75% of that, counting any blind they paid
    assert_eq!(game.stack_of(9) + game.bet_of(9), 1500);
    assert!(game.table.chips_add_up());
}

#[test]
fn joining_is_a_join_in_the_ledger() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 9);
    join_table(&mut game, 9).unwrap();
    finish_hand(&mut game);
    game.start_hand();
    let joined = Entry {
        reason: Reason::Join { to: 9 },
        chips: 1500,
    };
    assert!(game.table.ledger().entries().contains(&joined));
}

#[test]
fn two_joiners_get_the_same_amount_and_sit_in_the_order_they_tapped() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 9);
    join(&mut game, 5);
    join_table(&mut game, 5).unwrap();
    join_table(&mut game, 9).unwrap();
    finish_hand(&mut game);
    game.start_hand();
    let seats: Vec<PlayerId> = game.table.seats().iter().map(|seat| seat.player).collect();
    assert_eq!(seats[3..], [5, 9]);
    for player in [5, 9] {
        assert_eq!(game.stack_of(player) + game.bet_of(player), 1500);
    }
}

#[test]
fn only_watchers_can_join_and_tapping_twice_is_fine() {
    let mut game = started_game(&[4, 1, 7]);
    assert_eq!(join_table(&mut game, 4), Err("not_watching"));
    join(&mut game, 9);
    join_table(&mut game, 9).unwrap();
    join_table(&mut game, 9).unwrap();
    assert_eq!(game.joining, [9]);
}

#[test]
fn a_full_table_can_t_take_another_seat() {
    let mut game = started_game(&(1..=9).collect::<Vec<_>>());
    join(&mut game, 20);
    join(&mut game, 21);
    join_table(&mut game, 20).unwrap();
    assert_eq!(join_table(&mut game, 21), Err("table_full"));
}

#[test]
fn a_joiner_who_leaves_before_the_next_hand_isn_t_seated() {
    let mut game = started_game(&[4, 1, 7]);
    join(&mut game, 9);
    join_table(&mut game, 9).unwrap();
    game.player_left(9, &mut GameCtx::default());
    finish_hand(&mut game);
    game.start_hand();
    assert_eq!(game.table.seats().len(), 3);
}
