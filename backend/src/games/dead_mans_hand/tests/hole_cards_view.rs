// Hole cards in the view: your own, and others' only once they're shown
use super::*;

fn codes(game: &DeadMansHand, player: PlayerId) -> Value {
    let hole = game.hole_cards[&player];
    json!([hole[0].to_string(), hole[1].to_string()])
}

fn seat(view: &Value, player: PlayerId) -> Value {
    let seats = view["seats"].as_array().unwrap();
    seats
        .iter()
        .find(|seat| seat["player"] == player)
        .unwrap()
        .clone()
}

fn act(game: &mut DeadMansHand, player: PlayerId, kind: &str) {
    send(game, player, json!({ "kind": kind })).unwrap();
}

#[test]
fn each_player_sees_their_own_two_cards() {
    let game = started_game(&[4, 1, 7]);
    for player in [4, 1, 7] {
        assert_eq!(game.view_for(player)["your_cards"], codes(&game, player));
    }
}

#[test]
fn nobody_sees_anyone_else_s_cards_during_a_hand() {
    let game = started_game(&[4, 1, 7]);
    let view = game.view_for(4).to_string();
    for other in [1, 7] {
        for card in game.hole_cards[&other] {
            assert!(!view.contains(&format!("\"{card}\"")), "{card} leaked");
        }
    }
    for player in [4, 1, 7] {
        assert_eq!(seat(&game.view_for(4), player)["shown"], Value::Null);
    }
}

#[test]
fn someone_not_dealt_in_has_no_cards() {
    let game = started_game(&[4, 1, 7]);
    assert_eq!(game.view_for(9)["your_cards"], Value::Null);
}

#[test]
fn cards_shown_after_an_uncontested_win_reach_everyone() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    let winner = order[2];
    assert_eq!(seat(&game.view_for(order[0]), winner)["shown"], Value::Null);
    act(&mut game, winner, "show");
    for viewer in order {
        let view = game.view_for(viewer);
        assert_eq!(seat(&view, winner)["shown"], codes(&game, winner));
    }
}

#[test]
fn a_showdown_shows_the_hands_still_in_but_not_the_folded_ones() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(&mut game, player, if owes { "call" } else { "check" });
    }
    let view = game.view_for(order[0]);
    assert_eq!(seat(&view, order[0])["shown"], Value::Null);
    assert_eq!(seat(&view, order[1])["shown"], codes(&game, order[1]));
    assert_eq!(seat(&view, order[2])["shown"], codes(&game, order[2]));
}

#[test]
fn once_a_pot_is_paid_out_the_middle_and_the_bets_are_empty() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], "fold");
    act(&mut game, order[1], "fold");
    let view = game.view_for(order[2]);
    assert_eq!(view["pots"], json!([]));
    let seats = view["seats"].as_array().unwrap();
    assert!(seats.iter().all(|seat| seat["bet"] == 0));
}
