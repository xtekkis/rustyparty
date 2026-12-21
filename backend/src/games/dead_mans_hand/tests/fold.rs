// Folding
use super::*;

fn fold(game: &mut DeadMansHand, player: PlayerId) -> Result<(), GameError> {
    send(game, player, json!({ "kind": "fold" }))
}

#[test]
fn a_fold_passes_the_turn_to_the_next_player() {
    let mut game = started_game(&[4, 1, 7, 2, 9]);
    let order = from_the_button(&game);
    fold(&mut game, order[3]).unwrap();
    assert!(game.folded.contains(&order[3]));
    assert_eq!(game.turn, Some(order[4]));
    // Round the end of the table to the button
    fold(&mut game, order[4]).unwrap();
    assert_eq!(game.turn, Some(order[0]));
}

#[test]
fn only_the_player_whose_turn_it_is_can_fold() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    let turn = game.turn;
    for player in [order[1], order[2], 5] {
        let error = fold(&mut game, player).unwrap_err();
        assert_eq!(error.code, "not_your_turn", "player {player}");
    }
    assert!(game.folded.is_empty());
    assert_eq!(game.turn, turn);
}

#[test]
fn players_who_folded_are_skipped() {
    let mut game = started_game(&[4, 1, 7, 2, 9]);
    let order = from_the_button(&game);
    // The two after the big blind folded, and it's back to the button
    game.folded.extend([order[3], order[4]]);
    game.turn = Some(order[2]);
    game.pass_turn();
    assert_eq!(game.turn, Some(order[0]));
}

#[test]
fn once_everyone_else_folds_nobody_acts() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The button, then the small blind, leaving the big blind
    fold(&mut game, order[0]).unwrap();
    fold(&mut game, order[1]).unwrap();
    assert_eq!(game.turn, None);
    // And they can't fold any more
    assert_eq!(fold(&mut game, order[2]).unwrap_err().code, "not_your_turn");
}

#[test]
fn heads_up_one_fold_ends_it() {
    let mut game = started_game(&[4, 1]);
    let first = game.turn.unwrap();
    fold(&mut game, first).unwrap();
    assert_eq!(game.turn, None);
}

#[test]
fn the_next_hand_deals_everyone_back_in() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    fold(&mut game, first).unwrap();
    game.start_hand();
    assert!(game.folded.is_empty());
}
