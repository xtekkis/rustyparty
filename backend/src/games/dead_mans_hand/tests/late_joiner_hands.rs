// Late joiners through whole hands
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;

fn act(game: &mut DeadMansHand, player: PlayerId, action: Value) {
    send(game, player, action).unwrap();
}

fn kind(name: &str) -> Value {
    json!({ "kind": name })
}

// A new phone joins the room and taps Join table
fn join_and_sit(game: &mut DeadMansHand, player: PlayerId) {
    game.player_joined(player, &mut GameCtx::default());
    act(game, player, kind("join"));
}

// Everyone who owes calls and the rest check, to the end of the hand
fn call_round(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, kind(if owes { "call" } else { "check" }));
    }
}

// Everyone who owes folds and the rest check
fn fold_round(game: &mut DeadMansHand) {
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        act(game, player, kind(if owes { "fold" } else { "check" }));
    }
}

#[test]
fn a_joiner_waits_out_the_hand_then_plays_like_everyone_else() {
    let mut game = started_game(&[4, 1, 7]);
    join_and_sit(&mut game, 9);
    // They can't act in the hand they joined during
    let error = send(&mut game, 9, kind("fold")).unwrap_err();
    assert_eq!(error.code, "not_your_turn");
    call_round(&mut game);
    let mut had_the_button = false;
    for _ in 0..8 {
        game.start_hand();
        assert!(game.hole_cards.contains_key(&9));
        had_the_button |= game.table.button() == Some(9);
        call_round(&mut game);
        assert!(game.table.chips_add_up());
    }
    // In eight hands with four players the button came round to them too
    assert!(had_the_button);
}

#[test]
fn joining_between_hands_seats_them_at_the_next_one() {
    let mut game = started_game(&[4, 1, 7]);
    fold_round(&mut game);
    assert!(!game.hand_running);
    join_and_sit(&mut game, 9);
    game.start_hand();
    assert!(game.hole_cards.contains_key(&9));
}

#[test]
fn a_joiner_s_chips_count_a_comeback_from_the_same_hand_end() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    // The button hands everything over and is dead after the first hand
    let stack = game.stack_of(order[0]);
    game.table
        .move_chips(
            Reason::Gift {
                from: order[0],
                to: order[2],
            },
            stack,
        )
        .unwrap();
    fold_round(&mut game);
    game.start_hand();
    let big_blind = game.players_from_the_button()[1];
    act(
        &mut game,
        order[0],
        json!({ "kind": "side_bet", "pick": big_blind }),
    );
    join_and_sit(&mut game, 9);
    fold_round(&mut game);
    // The dead player called it: 75% of 2,000
    assert_eq!(game.stack_of(order[0]), 1500);
    game.start_hand();
    // The joiner sits down after that: 9,500 over four seats rounds down to 2,360, and 75%
    assert_eq!(game.stack_of(9) + game.bet_of(9), 1770);
    assert!(game.table.chips_add_up());
}

#[test]
fn a_joiner_fills_the_gap_a_leaver_left() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    game.player_left(order[1], &mut GameCtx::default());
    join_and_sit(&mut game, 9);
    fold_round(&mut game);
    game.start_hand();
    let seated: Vec<PlayerId> = game.table.seats().iter().map(|seat| seat.player).collect();
    assert_eq!(seated.len(), 3);
    assert_eq!(seated.last(), Some(&9));
    assert!(game.table.chips_add_up());
}

#[test]
fn nobody_is_seated_once_time_is_up() {
    let mut game = started_game(&[4, 1, 7]);
    game.length = Duration::from_secs(20 * 60);
    for _ in 0..20 {
        let timer = crate::games::dead_mans_hand::clock::MINUTE_TIMER;
        game.handle_timer(timer, &mut GameCtx::default());
    }
    join_and_sit(&mut game, 9);
    fold_round(&mut game);
    assert!(game.is_finished());
    assert_eq!(game.table.seats().len(), 3);
}
