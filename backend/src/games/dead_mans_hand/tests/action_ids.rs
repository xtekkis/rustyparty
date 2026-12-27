// Every poker action carries an id made by the phone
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
