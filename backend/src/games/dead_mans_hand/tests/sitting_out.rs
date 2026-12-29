// Three timeouts in a row and a player sits out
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
