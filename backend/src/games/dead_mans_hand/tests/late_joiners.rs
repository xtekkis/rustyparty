// Late joiners watch the table
use super::*;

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
