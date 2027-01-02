// Dead Man's Hand tests, one file per part of the game. The helpers they share are here
use super::*;
use rand::SeedableRng;
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

mod action_ids;
mod all_in;
mod betting_rounds;
mod blinds;
mod button;
mod call;
mod check;
mod chips;
mod clock;
mod comeback_hands;
mod comebacks;
mod dead;
mod dealing;
mod double_taps;
mod evaluator;
mod flop;
mod fold;
mod game_end;
mod gifts;
mod hint;
mod hint_view;
mod hole_cards_view;
mod late_joiner_hands;
mod late_joiners;
mod leaving;
mod ledger;
mod pots;
mod privacy;
mod raise;
mod reopening;
mod round_end;
mod seats;
mod settings;
mod setup;
mod showdown;
mod side_bet;
mod side_pot_hands;
mod sitting_out;
mod split_pot_hands;
mod split_pots;
mod table_average;
mod too_few_players;
mod turn_and_river;
mod turn_timer;
mod turns;
mod turns_after_the_flop;
mod uncalled;
mod uncontested;
mod unruly_tables;
mod view;

// Players who just sat down, before the first hand
fn seated_table(players: &[PlayerId]) -> Table {
    let mut table = Table::default();
    table.seat_everyone(players);
    table
}

// A normal game with these players at the table, the same every run
fn started_game(players: &[PlayerId]) -> DeadMansHand {
    started_with_seed(players, 1)
}

// The same, with its own luck
fn started_with_seed(players: &[PlayerId], seed: u64) -> DeadMansHand {
    let mut game = DeadMansHand::new(
        Duration::from_secs(40 * 60),
        HandHint::HandAndAiming,
        StdRng::seed_from_u64(seed),
    );
    game.start(players, &mut GameCtx::default());
    game
}

// The players in order, starting with the one who has the button
fn from_the_button(game: &DeadMansHand) -> Vec<PlayerId> {
    (0..game.table.seats().len())
        .filter_map(|steps| game.table.seat_after_button(steps))
        .map(|seat| seat.player)
        .collect()
}

// This player sends an action
fn send(game: &mut DeadMansHand, player: PlayerId, action: Value) -> Result<(), GameError> {
    game.handle_action(player, with_id(action), &mut GameCtx::default())
}

// The action with a new action_id, the way a phone sends it
fn with_id(mut action: Value) -> Value {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    action["action_id"] = json!(format!("test-{id}"));
    action
}
