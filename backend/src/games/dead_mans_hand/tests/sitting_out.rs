// Three timeouts in a row and a player sits out, until they're back or their phone reconnects
use super::*;

// The turn timer runs out for whoever has the turn
fn time_out(game: &mut DeadMansHand) {
    let timer = game.turn_timer();
    game.handle_timer(timer, &mut GameCtx::default());
}

// Plays hands where this player never acts and the others check or call, until they've timed
// out this many times. A new hand starts whenever one ends
fn let_time_run_out(game: &mut DeadMansHand, idle: PlayerId, times: u32) {
    let mut timeouts = 0;
    while timeouts < times {
        match game.turn {
            Some(player) if player == idle => {
                time_out(game);
                timeouts += 1;
            }
            Some(player) => {
                let owes = game.bet_of(player) < game.bet_to_match;
                let kind = if owes { "call" } else { "check" };
                send(game, player, json!({ "kind": kind })).unwrap();
            }
            None => game.start_hand(),
        }
    }
}

// Plays on until the hand in progress is over, then deals the next one
fn next_hand(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        let kind = if owes { "call" } else { "check" };
        send(game, player, json!({ "kind": kind })).unwrap();
    }
    game.start_hand();
}

#[test]
fn three_timeouts_in_a_row_sit_a_player_out() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let idle = from_the_button(&game)[3];
    let_time_run_out(&mut game, idle, 2);
    assert!(!game.sitting_out.contains(&idle));
    let_time_run_out(&mut game, idle, 1);
    assert!(game.sitting_out.contains(&idle));
}

#[test]
fn acting_starts_the_count_over() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let idle = from_the_button(&game)[3];
    let_time_run_out(&mut game, idle, 2);
    // Their turn comes round again and this time they act
    while game.turn != Some(idle) {
        match game.turn {
            Some(player) => {
                let owes = game.bet_of(player) < game.bet_to_match;
                let kind = if owes { "call" } else { "check" };
                send(&mut game, player, json!({ "kind": kind })).unwrap();
            }
            None => game.start_hand(),
        }
    }
    let owes = game.bet_of(idle) < game.bet_to_match;
    let kind = if owes { "call" } else { "check" };
    send(&mut game, idle, json!({ "kind": kind })).unwrap();
    let_time_run_out(&mut game, idle, 2);
    assert!(!game.sitting_out.contains(&idle));
}

#[test]
fn a_player_sitting_out_gets_no_cards_pays_no_blinds_and_keeps_their_stack() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let idle = from_the_button(&game)[3];
    let_time_run_out(&mut game, idle, 3);
    let stack = game.stack_of(idle);
    for _ in 0..8 {
        next_hand(&mut game);
        assert!(!game.hole_cards.contains_key(&idle));
        assert_eq!(game.bet_of(idle), 0);
        assert_ne!(game.table.button(), Some(idle));
        assert_eq!(game.stack_of(idle), stack);
    }
}

#[test]
fn the_button_and_blinds_go_round_the_players_still_dealt_in() {
    let mut game = started_game(&[4, 1, 7, 2]);
    game.sitting_out.insert(7);
    for _ in 0..6 {
        next_hand(&mut game);
        let players = game.players_from_the_button();
        assert_eq!(players.len(), 3);
        assert!(!players.contains(&7));
        // The two after the button pay the blinds, and the button acts first
        assert_eq!(game.bet_of(players[0]), 10);
        assert_eq!(game.bet_of(players[1]), 20);
        assert_eq!(game.turn, Some(players[2]));
    }
}

#[test]
fn two_players_left_in_play_heads_up_with_three_seats() {
    let mut game = started_game(&[4, 1, 7]);
    game.sitting_out.insert(7);
    next_hand(&mut game);
    let button = game.table.button().unwrap();
    // The button pays the small blind and goes first, as heads-up does
    assert_eq!(game.bet_of(button), 10);
    assert_eq!(game.turn, Some(button));
}

#[test]
fn a_player_sitting_out_shows_as_away() {
    let mut game = started_game(&[4, 1, 7]);
    game.sitting_out.insert(7);
    let view = game.view_for(4);
    let seats = view["seats"].as_array().unwrap();
    let seat = seats.iter().find(|seat| seat["player"] == 7).unwrap();
    assert_eq!(seat["state"], "away");
}

#[test]
fn no_hand_with_fewer_than_two_players_dealt_in() {
    let mut game = started_game(&[4, 1, 7]);
    game.sitting_out.extend([1, 7]);
    next_hand(&mut game);
    assert!(!game.hand_running);
    assert!(game.hole_cards.is_empty());
    assert_eq!(game.turn, None);
}

fn back(game: &mut DeadMansHand, player: PlayerId) -> Result<(), GameError> {
    send(game, player, json!({ "kind": "back" }))
}

fn seat_state(game: &DeadMansHand, player: PlayerId) -> Value {
    let view = game.view_for(player);
    let seats = view["seats"].as_array().unwrap();
    seats.iter().find(|seat| seat["player"] == player).unwrap()["state"].clone()
}

#[test]
fn i_m_back_deals_them_in_at_the_next_hand() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let idle = from_the_button(&game)[3];
    let_time_run_out(&mut game, idle, 3);
    next_hand(&mut game);
    assert!(!game.hole_cards.contains_key(&idle));
    back(&mut game, idle).unwrap();
    // Not in the hand already being played
    assert!(!game.hole_cards.contains_key(&idle));
    assert_eq!(seat_state(&game, idle), "away");
    next_hand(&mut game);
    assert!(game.hole_cards.contains_key(&idle));
    assert_eq!(seat_state(&game, idle), "in");
}

#[test]
fn coming_back_starts_the_timeouts_over() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let idle = from_the_button(&game)[3];
    let_time_run_out(&mut game, idle, 3);
    back(&mut game, idle).unwrap();
    next_hand(&mut game);
    // One more timeout isn't a fourth in a row
    let_time_run_out(&mut game, idle, 1);
    assert!(!game.sitting_out.contains(&idle));
}

#[test]
fn only_a_player_sitting_out_can_come_back() {
    let mut game = started_game(&[4, 1, 7]);
    let error = back(&mut game, 4).unwrap_err();
    assert_eq!(error.code, "not_sitting_out");
}

#[test]
fn coming_back_works_whoever_has_the_turn() {
    let mut game = started_game(&[4, 1, 7, 2]);
    game.sitting_out.insert(7);
    next_hand(&mut game);
    assert_ne!(game.turn, Some(7));
    let turn = game.turn;
    back(&mut game, 7).unwrap();
    assert_eq!(game.turn, turn);
}

#[test]
fn a_phone_that_reconnects_is_dealt_in_at_the_next_hand() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let idle = from_the_button(&game)[3];
    // Their phone drops and their turns run out until they sit out
    game.player_away(idle, &mut GameCtx::default());
    let_time_run_out(&mut game, idle, 3);
    next_hand(&mut game);
    assert!(!game.hole_cards.contains_key(&idle));
    game.player_back(idle, &mut GameCtx::default());
    assert!(!game.sitting_out.contains(&idle));
    // Not in the hand already being played
    assert!(!game.hole_cards.contains_key(&idle));
    next_hand(&mut game);
    assert!(game.hole_cards.contains_key(&idle));
}

#[test]
fn reconnecting_starts_the_timeouts_over() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let idle = from_the_button(&game)[3];
    game.player_away(idle, &mut GameCtx::default());
    let_time_run_out(&mut game, idle, 2);
    game.player_back(idle, &mut GameCtx::default());
    // Two more aren't the third and fourth in a row
    let_time_run_out(&mut game, idle, 2);
    assert!(!game.sitting_out.contains(&idle));
}
