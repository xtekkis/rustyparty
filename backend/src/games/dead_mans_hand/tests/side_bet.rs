// The side bet: a dead player picks who wins the hand they sit out
use super::*;

fn bet(game: &mut DeadMansHand, player: PlayerId, pick: PlayerId) -> Result<(), &'static str> {
    send(game, player, json!({ "kind": "side_bet", "pick": pick })).map_err(|error| error.code)
}

// A four player game where 2 is dead
fn with_a_dead_player() -> DeadMansHand {
    let mut game = started_game(&[4, 1, 7, 2]);
    game.dead.insert(2);
    game
}

#[test]
fn a_dead_player_picks_someone_in_the_hand() {
    let mut game = with_a_dead_player();
    game.hole_cards.remove(&2);
    bet(&mut game, 2, 4).unwrap();
    assert_eq!(game.side_bets[&2], 4);
    assert_eq!(game.view_for(2)["your_side_bet"], 4);
}

#[test]
fn the_pick_can_be_made_before_the_hand_starts() {
    let mut game = with_a_dead_player();
    game.hand_running = false;
    bet(&mut game, 2, 7).unwrap();
}

#[test]
fn only_the_dead_make_side_bets() {
    let mut game = with_a_dead_player();
    assert_eq!(bet(&mut game, 4, 1), Err("not_dead"));
}

#[test]
fn one_pick_only() {
    let mut game = with_a_dead_player();
    game.hole_cards.remove(&2);
    bet(&mut game, 2, 4).unwrap();
    assert_eq!(bet(&mut game, 2, 1), Err("already_bet"));
    assert_eq!(game.side_bets[&2], 4);
}

#[test]
fn the_pick_has_to_be_in_the_hand() {
    let mut game = with_a_dead_player();
    game.hole_cards.remove(&2);
    // Not at the table, themselves, and someone sitting out before the next hand
    assert_eq!(bet(&mut game, 2, 9), Err("not_in_the_hand"));
    assert_eq!(bet(&mut game, 2, 2), Err("not_in_the_hand"));
    game.hand_running = false;
    game.sitting_out.insert(7);
    assert_eq!(bet(&mut game, 2, 7), Err("not_in_the_hand"));
    assert!(game.side_bets.is_empty());
}

#[test]
fn nobody_sees_anyone_else_s_side_bet() {
    let mut game = with_a_dead_player();
    game.hole_cards.remove(&2);
    bet(&mut game, 2, 4).unwrap();
    assert_eq!(game.view_for(4)["your_side_bet"], Value::Null);
}

#[test]
fn a_dead_player_who_leaves_takes_their_bet_with_them() {
    let mut game = with_a_dead_player();
    game.hole_cards.remove(&2);
    bet(&mut game, 2, 4).unwrap();
    game.player_left(2, &mut GameCtx::default());
    assert!(game.side_bets.is_empty());
}
