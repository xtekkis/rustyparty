// Dead Man's Hand tests, one file per part of the game. The helpers they share are here
use super::*;

mod chips;
mod evaluator;
mod hint;
mod ledger;
mod seats;
mod settings;
mod setup;

// A normal game with these players at the table
fn started_game(players: &[PlayerId]) -> DeadMansHand {
    let mut game = DeadMansHand::new(Duration::from_secs(40 * 60), HandHint::HandAndAiming);
    game.start(players, &mut GameCtx::default());
    game
}
