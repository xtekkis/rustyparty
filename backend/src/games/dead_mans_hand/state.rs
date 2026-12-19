// The table: who sits where, and their chips
use crate::games::PlayerId;

// Play chips, always whole
pub type Chips = u32;

pub const STARTING_CHIPS: Chips = 2000;

// One player's place at the table
#[derive(Debug, PartialEq)]
pub struct Seat {
    pub player: PlayerId,
    // What they have in front of them, not counting what's in the pot
    pub stack: Chips,
}

// A seat for each player in the order they joined the room, all with the same chips
pub fn seat_players(players: &[PlayerId]) -> Vec<Seat> {
    players
        .iter()
        .map(|&player| Seat {
            player,
            stack: STARTING_CHIPS,
        })
        .collect()
}
