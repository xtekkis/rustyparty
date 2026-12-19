// The chip ledger and what each kind of entry does
use crate::games::dead_mans_hand::ledger::{Entry, Ledger, Place, Reason};

#[test]
fn each_reason_moves_chips_between_the_right_places() {
    let (bank, pot) = (Place::Bank, Place::Pot);
    let (one, two) = (Place::Player(1), Place::Player(2));
    let cases = [
        (Reason::Start { to: 1 }, bank, one),
        (Reason::Blind { from: 1 }, one, pot),
        (Reason::Bet { from: 1 }, one, pot),
        (Reason::Win { to: 1 }, pot, one),
        (Reason::Refund { to: 1 }, pot, one),
        (Reason::Gift { from: 1, to: 2 }, one, two),
        (Reason::Comeback { to: 1 }, bank, one),
        (Reason::Join { to: 1 }, bank, one),
        (Reason::Leave { from: 1 }, one, bank),
    ];
    for (reason, from, to) in cases {
        assert_eq!(reason.route(), (from, to), "{reason:?}");
    }
}

#[test]
fn entries_stay_in_the_order_they_happened() {
    let blind = Entry {
        reason: Reason::Blind { from: 1 },
        chips: 10,
    };
    let bet = Entry {
        reason: Reason::Bet { from: 2 },
        chips: 40,
    };
    let mut ledger = Ledger::default();
    assert!(ledger.entries().is_empty());
    ledger.record(blind);
    ledger.record(bet);
    // The same move twice is two entries
    ledger.record(blind);
    assert_eq!(ledger.entries(), [blind, bet, blind]);
}
