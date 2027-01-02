// Timers, dropped phones, sitting out, leaving and late joiners, all mixed up over many hands
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use rand::RngExt;
use rand::seq::IndexedRandom;

// Whatever happens, these always hold
fn assert_sound(game: &DeadMansHand, moment: &str) {
    assert!(game.table.chips_add_up(), "chips {moment}");
    assert!(!game.chips_are_off, "chips {moment}");
    if let Some(player) = game.turn {
        let acts = game.can_act(player);
        assert!(acts, "{player} has the turn but can't act {moment}");
        assert!(!game.is_finished(), "a turn in a finished game {moment}");
    }
    if game.table.seats().len() < 2 {
        let over = game.is_finished();
        assert!(over, "too few seats but still playing {moment}");
    }
}

// One player at the table, picked by the dice
fn anyone(game: &DeadMansHand, dice: &mut StdRng) -> Option<PlayerId> {
    let seats: Vec<PlayerId> = game.table.seats().iter().map(|seat| seat.player).collect();
    seats.choose(dice).copied()
}

// Something the player whose turn it is might send. Some are refused, which is fine
fn any_action(game: &DeadMansHand, dice: &mut StdRng) -> Value {
    match dice.random_range(0..6) {
        0 => json!({ "kind": "fold" }),
        1 => json!({ "kind": "check" }),
        2 | 3 => json!({ "kind": "call" }),
        4 => json!({ "kind": "raise", "to": game.bet_to_match + game.min_raise }),
        _ => json!({ "kind": "all_in" }),
    }
}

// Plays a table where phones drop and come back, turns run out, players sit out, come back
// and leave, until the game ends or 400 things have happened. Returns how many hands started
fn unruly_table(seed: u64) -> (DeadMansHand, u32) {
    let mut game = started_with_seed(&[4, 1, 7, 2, 9], seed);
    let mut dice = StdRng::seed_from_u64(seed);
    let mut hands = 1;
    for step in 0..400 {
        if game.is_finished() {
            break;
        }
        let moment = format!("at step {step}, seed {seed}");
        let roll = dice.random_range(0..100);
        match game.turn {
            None if roll < 85 => {
                game.start_hand();
                if game.hand_running {
                    hands += 1;
                    for player in &game.sitting_out {
                        assert!(!game.hole_cards.contains_key(player), "dealt {moment}");
                    }
                }
            }
            Some(player) if roll < 25 || game.away.contains(&player) => {
                let timer = game.turn_timer();
                game.handle_timer(timer, &mut GameCtx::default());
            }
            Some(player) if roll < 85 => {
                let action = any_action(&game, &mut dice);
                let _ = send(&mut game, player, action);
            }
            _ => {
                let Some(player) = anyone(&game, &mut dice) else {
                    break;
                };
                let mut ctx = GameCtx::default();
                match roll {
                    85..=89 => game.player_away(player, &mut ctx),
                    90..=95 => game.player_back(player, &mut ctx),
                    96 => {
                        let _ = send(&mut game, player, json!({ "kind": "back" }));
                    }
                    97 => {
                        // Someone new joins the room and asks for a seat
                        let newcomer = 100 + u32::try_from(step).unwrap();
                        game.player_joined(newcomer, &mut ctx);
                        let _ = send(&mut game, newcomer, json!({ "kind": "join" }));
                    }
                    _ => game.player_left(player, &mut ctx),
                }
            }
        }
        assert_sound(&game, &moment);
    }
    (game, hands)
}

#[test]
fn a_table_full_of_dropped_phones_timeouts_and_leavers_never_loses_a_chip() {
    let mut hands = 0;
    let mut finished = 0;
    for seed in 0..40 {
        let (game, played) = unruly_table(seed);
        hands += played;
        finished += u32::from(game.is_finished());
    }
    // It really did play hands, and some tables really did empty
    assert!(hands > 200, "only {hands} hands");
    assert!(finished > 0, "no table ever ran out of players");
}

#[test]
fn a_dropped_phone_sits_out_then_leaves_and_the_last_two_play_on() {
    let mut game = started_game(&[4, 1, 7]);
    let gone = from_the_button(&game)[0];
    game.player_away(gone, &mut GameCtx::default());
    // Their 10 second turns run out three times
    let mut timeouts = 0;
    while timeouts < 3 {
        match game.turn {
            Some(player) if player == gone => {
                let timer = game.turn_timer();
                game.handle_timer(timer, &mut GameCtx::default());
                timeouts += 1;
            }
            Some(player) => {
                let owes = game.bet_of(player) < game.bet_to_match;
                let kind = if owes { "call" } else { "check" };
                send(&mut game, player, json!({ "kind": kind })).unwrap();
            }
            None => game.start_hand(),
        }
    }
    assert!(game.sitting_out.contains(&gone));
    // The room gives up on them after its 90 seconds
    game.player_left(gone, &mut GameCtx::default());
    assert_eq!(game.table.seats().len(), 2);
    assert!(!game.is_finished());
    assert!(game.table.chips_add_up());
}

#[test]
fn a_blind_that_takes_every_chip_doesnt_get_the_first_turn() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // Heads-up next hand: the button pays the small blind and would act first
    send(&mut game, order[0], json!({ "kind": "fold" })).unwrap();
    send(&mut game, order[1], json!({ "kind": "fold" })).unwrap();
    game.player_left(order[0], &mut GameCtx::default());
    // The small blind next hand has only 10 chips, all of which go in as the blind
    let next_button = from_the_button(&game)[1];
    let extra = game.stack_of(next_button) - 10;
    game.table
        .move_chips(Reason::Leave { from: next_button }, extra)
        .unwrap();
    game.start_hand();
    assert_eq!(game.table.button(), Some(next_button));
    assert_eq!(game.stack_of(next_button), 0);
    // The other player, the big blind, acts instead
    assert_ne!(game.turn, Some(next_button));
    assert!(game.turn.is_some());
}
