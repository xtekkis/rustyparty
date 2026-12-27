// Every poker action carries an id made by the phone, and a repeated id only acts once
use super::*;

fn fold_with(id: Value) -> Value {
    json!({ "kind": "fold", "action_id": id })
}

#[test]
fn an_action_with_an_id_is_accepted() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    let id = json!("6f1c2a9e-3b7d-4c51-9a0e-2d8f4b6c1e73");
    let result = game.handle_action(first, fold_with(id), &mut GameCtx::default());
    assert_eq!(result, Ok(()));
    assert!(game.folded.contains(&first));
}

#[test]
fn an_action_without_a_good_id_is_refused_and_changes_nothing() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    let too_long = "x".repeat(65);
    for action in [
        json!({ "kind": "fold" }),
        fold_with(json!("")),
        fold_with(json!(too_long)),
        fold_with(json!(42)),
        fold_with(Value::Null),
    ] {
        let result = game.handle_action(first, action.clone(), &mut GameCtx::default());
        assert_eq!(result.unwrap_err().code, "bad_action_id", "{action}");
    }
    assert!(game.folded.is_empty());
    assert_eq!(game.turn, Some(first));
}

#[test]
fn an_id_of_64_characters_is_fine() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    let action = fold_with(json!("x".repeat(64)));
    game.handle_action(first, action, &mut GameCtx::default())
        .unwrap();
}

#[test]
fn an_unknown_action_is_still_unknown_whatever_its_id() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    let action = json!({ "kind": "dance", "action_id": "a" });
    let result = game.handle_action(first, action, &mut GameCtx::default());
    assert_eq!(result.unwrap_err().code, "unknown_action");
}

fn act_with(
    game: &mut DeadMansHand,
    player: PlayerId,
    kind: &str,
    id: &str,
) -> Result<(), GameError> {
    let action = json!({ "kind": kind, "action_id": id });
    game.handle_action(player, action, &mut GameCtx::default())
}

#[test]
fn the_same_id_twice_only_acts_once() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act_with(&mut game, order[0], "call", "tap-1").unwrap();
    // The second tap is quietly ignored, so the small blind still has the turn
    act_with(&mut game, order[0], "call", "tap-1").unwrap();
    assert_eq!(game.turn, Some(order[1]));
    assert_eq!(game.bet_of(order[0]), 20);
}

#[test]
fn a_repeat_after_the_turn_moved_on_is_ignored_not_refused() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act_with(&mut game, order[0], "fold", "tap-2").unwrap();
    // A resend from a phone that reconnected: not their turn any more, but no error either
    assert_eq!(act_with(&mut game, order[0], "fold", "tap-2"), Ok(()));
}

#[test]
fn a_refused_action_can_be_tried_again_with_the_same_id() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // Too early: not their turn yet
    let error = act_with(&mut game, order[1], "call", "tap-1").unwrap_err();
    assert_eq!(error.code, "not_your_turn");
    act_with(&mut game, order[0], "call", "tap-9").unwrap();
    act_with(&mut game, order[1], "call", "tap-1").unwrap();
    assert_eq!(game.bet_of(order[1]), 20);
}

#[test]
fn ids_are_each_player_s_own() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // Two phones that happened to make the same id
    act_with(&mut game, order[0], "call", "same").unwrap();
    act_with(&mut game, order[1], "call", "same").unwrap();
    assert_eq!(game.bet_of(order[1]), 20);
}

#[test]
fn only_the_last_16_ids_are_kept() {
    // Heads-up, the two players check every street, then start new hands, for 40 actions each
    let mut game = started_game(&[4, 1]);
    let mut taps = 0;
    while taps < 80 {
        match game.turn {
            Some(player) => {
                let owes = game.bet_of(player) < game.bet_to_match;
                let kind = if owes { "call" } else { "check" };
                act_with(&mut game, player, kind, &format!("tap-{taps}")).unwrap();
                taps += 1;
            }
            None => game.start_hand(),
        }
    }
    for player in [4, 1] {
        let recent = &game.recent_action_ids[&player];
        assert_eq!(recent.len(), 16);
        // The newest is last, and the oldest ones are gone
        assert!(!recent.contains(&"tap-0".to_string()));
    }
}
