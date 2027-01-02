// The table: who sits where, their chips and the pot
use rand::Rng;
use rand::seq::IteratorRandom;

use super::ledger::{Entry, Ledger, Place, Reason};
use crate::games::PlayerId;

// Play chips, always whole
pub type Chips = u32;

pub const STARTING_CHIPS: Chips = 2000;

// One player's place at the table
#[derive(Debug, PartialEq)]
pub struct Seat {
    pub player: PlayerId,
    // Private, so only Table::move_chips can change it
    stack: Chips,
}

impl Seat {
    // What they have in front of them, not counting what's in the pot
    pub fn stack(&self) -> Chips {
        self.stack
    }
}

// Why chips couldn't move
#[derive(Debug, PartialEq)]
pub enum MoveError {
    NotEnoughChips,
    NoSeat,
}

#[derive(Debug, Default)]
pub struct Table {
    // Clockwise, the order the turns go
    seats: Vec<Seat>,
    // Which seat has the dealer button. None until the first hand
    button: Option<usize>,
    pot: Chips,
    ledger: Ledger,
}

impl Table {
    // Seats everyone in the order they joined the room, with the same chips each
    pub fn seat_everyone(&mut self, players: &[PlayerId]) {
        for &player in players {
            self.seats.push(Seat { player, stack: 0 });
            self.move_chips(Reason::Start { to: player }, STARTING_CHIPS)
                .expect("they just sat down");
        }
    }

    // A late joiner sits down after everyone else, with no chips yet
    pub fn add_seat(&mut self, player: PlayerId) {
        self.seats.push(Seat { player, stack: 0 });
    }

    pub fn seats(&self) -> &[Seat] {
        &self.seats
    }

    // Who has the dealer button
    pub fn button(&self) -> Option<PlayerId> {
        Some(self.seats.get(self.button?)?.player)
    }

    // The seat this many steps clockwise from the button
    pub fn seat_after_button(&self, steps: usize) -> Option<&Seat> {
        self.seats.get((self.button? + steps) % self.seats.len())
    }

    // Everyone once round the table, starting after this player and ending with them
    pub fn clockwise_after(&self, player: PlayerId) -> Vec<PlayerId> {
        let Some(seat) = self.seats.iter().position(|seat| seat.player == player) else {
            return Vec::new();
        };
        let count = self.seats.len();
        (1..=count)
            .map(|steps| self.seats[(seat + steps) % count].player)
            .collect()
    }

    // A player gone for good loses their seat. It must be empty: their chips leave through the
    // ledger first. The button keeps its place, so it moves on to the right player next hand
    pub fn remove_seat(&mut self, player: PlayerId) {
        let Some(seat) = self.seats.iter().position(|seat| seat.player == player) else {
            return;
        };
        self.seats.remove(seat);
        self.button = match self.button {
            _ if self.seats.is_empty() => None,
            // A seat before the button: the button is one place further back now
            Some(button) if seat < button => Some(button - 1),
            // The button itself: it goes back one, so the next hand's is the seat after theirs
            Some(button) if seat == button => {
                Some(button.checked_sub(1).unwrap_or(self.seats.len() - 1))
            }
            button => button,
        };
    }

    // The button for the next hand: the next seat clockwise whose player is dealt in, or any
    // of them for the first hand
    pub fn move_button(&mut self, rng: &mut impl Rng, dealt_in: impl Fn(PlayerId) -> bool) {
        let count = self.seats.len();
        let can_have_it = |seat: &usize| dealt_in(self.seats[*seat].player);
        self.button = match self.button {
            Some(seat) => (1..=count)
                .map(|steps| (seat + steps) % count)
                .find(can_have_it),
            None => (0..count).filter(can_have_it).choose(rng),
        };
    }

    pub fn pot(&self) -> Chips {
        self.pot
    }

    pub fn ledger(&self) -> &Ledger {
        &self.ledger
    }

    // Whether the stacks and the pot hold exactly the chips the ledger says they should
    pub fn chips_add_up(&self) -> bool {
        let stacks: i64 = self.seats.iter().map(|seat| i64::from(seat.stack)).sum();
        stacks + i64::from(self.pot) == self.ledger.chips_in_play()
    }

    // Takes chips from the first seat without a ledger entry, the bug chips_add_up looks for
    #[cfg(test)]
    pub fn lose_chips(&mut self, chips: Chips) {
        self.seats[0].stack -= chips;
    }

    // The only way chips move: the stacks and the pot change, and the ledger says why.
    // If it can't be done, nothing changes
    pub fn move_chips(&mut self, reason: Reason, chips: Chips) -> Result<(), MoveError> {
        let (from, to) = reason.route();
        // Looked up before anything is taken, so chips never leave one place without arriving
        self.held_at(to)?;
        if let Some(held) = self.held_at(from)? {
            *held = held.checked_sub(chips).ok_or(MoveError::NotEnoughChips)?;
        }
        if let Some(held) = self.held_at(to)? {
            *held += chips;
        }
        self.ledger.record(Entry { reason, chips });
        Ok(())
    }

    // The chips in one place. None for the bank, which never runs out
    fn held_at(&mut self, place: Place) -> Result<Option<&mut Chips>, MoveError> {
        match place {
            Place::Bank => Ok(None),
            Place::Pot => Ok(Some(&mut self.pot)),
            Place::Player(player) => self
                .seats
                .iter_mut()
                .find(|seat| seat.player == player)
                .map(|seat| Some(&mut seat.stack))
                .ok_or(MoveError::NoSeat),
        }
    }
}
