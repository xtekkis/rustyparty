// The chip ledger: every move of chips, in the order it happened
use super::state::Chips;
use crate::games::PlayerId;

// Where chips can be. The bank is outside the table: it hands out new chips and takes back
// the ones that leave
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    Bank,
    Pot,
    Player(PlayerId),
}

// Why chips moved, with only the players that kind of move has
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reason {
    // The chips everyone starts with
    Start { to: PlayerId },
    Blind { from: PlayerId },
    // A call, a raise or an all-in
    Bet { from: PlayerId },
    Win { to: PlayerId },
    // The part of a bet nobody called
    Refund { to: PlayerId },
    Gift { from: PlayerId, to: PlayerId },
    // Back from the dead
    Comeback { to: PlayerId },
    // A late joiner sitting down
    Join { to: PlayerId },
    // Someone gone for good, their stack goes with them
    Leave { from: PlayerId },
}

impl Reason {
    // Where the chips come from and where they go
    pub fn route(self) -> (Place, Place) {
        match self {
            Reason::Start { to } | Reason::Comeback { to } | Reason::Join { to } => {
                (Place::Bank, Place::Player(to))
            }
            Reason::Blind { from } | Reason::Bet { from } => (Place::Player(from), Place::Pot),
            Reason::Win { to } | Reason::Refund { to } => (Place::Pot, Place::Player(to)),
            Reason::Gift { from, to } => (Place::Player(from), Place::Player(to)),
            Reason::Leave { from } => (Place::Player(from), Place::Bank),
        }
    }
}

// One move of chips
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Entry {
    pub reason: Reason,
    pub chips: Chips,
}

// Entries can be added and read, never changed or taken out
#[derive(Debug, Default)]
pub struct Ledger {
    entries: Vec<Entry>,
}

impl Ledger {
    pub fn record(&mut self, entry: Entry) {
        self.entries.push(entry);
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    // How many chips should be on the table: all the bank handed out, less what it took back
    pub fn chips_in_play(&self) -> i64 {
        self.entries
            .iter()
            .map(|entry| match entry.reason.route() {
                (Place::Bank, _) => i64::from(entry.chips),
                (_, Place::Bank) => -i64::from(entry.chips),
                _ => 0,
            })
            .sum()
    }
}
