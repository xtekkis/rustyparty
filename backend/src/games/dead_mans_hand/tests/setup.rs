// What the vote and the room need to know about the game
use std::time::Duration;

use crate::games::dead_mans_hand::info;
use crate::games::{GAMES, Settings};

#[test]
fn two_to_ten_players_and_no_deck_vote() {
    let info = info();
    assert_eq!(info.id, "dead_mans_hand");
    assert!(!info.fits(1));
    assert!(info.fits(2));
    assert!(info.fits(10));
    assert!(!info.fits(11));
    assert!(info.decks.is_empty());
}

#[test]
fn results_stay_twenty_seconds() {
    let game = (info().create)(&Settings::new(), None);
    assert_eq!(game.results_duration(), Duration::from_secs(20));
}

#[test]
fn not_in_the_vote_until_its_screens_can_play_it() {
    assert!(GAMES.iter().all(|game| game.id != "dead_mans_hand"));
}
