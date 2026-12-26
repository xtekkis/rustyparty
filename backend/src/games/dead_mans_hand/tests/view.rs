// What each phone is told about the table
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;

fn act(game: &mut DeadMansHand, player: PlayerId, action: Value) {
    send(game, player, action).unwrap();
}

#[test]
fn the_view_shows_every_seat_with_its_stack_and_bet() {
    let game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    let view = game.view_for(4);
    let seats = view["seats"].as_array().unwrap();
    // In the order they sat down
    let players: Vec<u64> = seats
        .iter()
        .map(|seat| seat["player"].as_u64().unwrap())
        .collect();
    assert_eq!(players, [4, 1, 7]);
    let seat_of = |player: PlayerId| {
        seats
            .iter()
            .find(|seat| seat["player"] == player)
            .unwrap()
            .clone()
    };
    assert_eq!(
        seat_of(order[2]),
        json!({ "player": order[2], "stack": 1980, "state": "in", "bet": 20, "shown": null })
    );
    assert_eq!(seat_of(order[0])["bet"], 0);
}

#[test]
fn the_view_shows_the_button_the_turn_and_what_to_match() {
    let game = started_game(&[4, 1, 7]);
    let view = game.view_for(4);
    assert_eq!(view["button"], json!(game.table.button()));
    assert_eq!(view["turn"], json!(game.turn));
    assert_eq!(view["bet_to_match"], 20);
    assert_eq!(view["min_raise"], 20);
    assert_eq!(view["blinds"], json!({ "small": 10, "big": 20 }));
}

#[test]
fn bets_this_round_stay_in_front_of_the_seats_until_the_round_ends() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    assert_eq!(game.view_for(4)["pots"], json!([]));
    act(&mut game, order[0], json!({ "kind": "call" }));
    act(&mut game, order[1], json!({ "kind": "call" }));
    act(&mut game, order[2], json!({ "kind": "check" }));
    // On the flop the 60 is in the middle and nobody has bet yet
    let view = game.view_for(4);
    assert_eq!(view["pots"], json!([60]));
    assert_eq!(view["board"].as_array().unwrap().len(), 3);
    let seats = view["seats"].as_array().unwrap();
    assert!(seats.iter().all(|seat| seat["bet"] == 0));
}

#[test]
fn folded_and_all_in_seats_say_so() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    act(&mut game, order[0], json!({ "kind": "fold" }));
    act(&mut game, order[1], json!({ "kind": "all_in" }));
    let view = game.view_for(4);
    let state_of = |player: PlayerId| {
        let seats = view["seats"].as_array().unwrap();
        seats.iter().find(|seat| seat["player"] == player).unwrap()["state"].clone()
    };
    assert_eq!(state_of(order[0]), "folded");
    assert_eq!(state_of(order[1]), "all_in");
    assert_eq!(state_of(order[2]), "in");
}

#[test]
fn side_pots_show_once_an_all_in_round_is_over() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The button has 100 and goes all in, the other two call and keep betting
    game.table
        .move_chips(Reason::Leave { from: order[0] }, 1900)
        .unwrap();
    act(&mut game, order[0], json!({ "kind": "all_in" }));
    act(&mut game, order[1], json!({ "kind": "call" }));
    act(&mut game, order[2], json!({ "kind": "call" }));
    // A bet of 200 on the flop, called, which ends the round
    act(&mut game, order[1], json!({ "kind": "raise", "to": 200 }));
    act(&mut game, order[2], json!({ "kind": "call" }));
    // The main pot of 300, then 400 only the other two can win
    assert_eq!(game.view_for(1)["pots"], json!([300, 400]));
}

#[test]
fn the_shared_cards_are_written_as_codes() {
    let mut game = started_game(&[4, 1]);
    game.board = vec!["As".parse().unwrap(), "10h".parse().unwrap()];
    assert_eq!(game.view_for(4)["board"], json!(["As", "10h"]));
}
