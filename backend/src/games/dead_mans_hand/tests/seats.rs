// Sitting down at the start of the game
use super::*;
use crate::games::dead_mans_hand::ledger::{Entry, Reason};

#[test]
fn players_sit_in_the_order_they_joined() {
    // Ids can be in any order, the table keeps the room's
    let table = seated_table(&[4, 1, 7]);
    let players: Vec<PlayerId> = table.seats().iter().map(|seat| seat.player).collect();
    assert_eq!(players, [4, 1, 7]);
}

#[test]
fn everyone_starts_with_2000_chips() {
    for players in [vec![1, 2], (1..=10).collect()] {
        let table = seated_table(&players);
        assert_eq!(table.seats().len(), players.len());
        assert!(table.seats().iter().all(|seat| seat.stack() == 2000));
        assert_eq!(table.pot(), 0);
    }
}

#[test]
fn the_starting_chips_are_in_the_ledger() {
    let table = seated_table(&[4, 1]);
    let start = |player| Entry {
        reason: Reason::Start { to: player },
        chips: 2000,
    };
    assert_eq!(table.ledger().entries(), [start(4), start(1)]);
}
