// The table average, which comebacks and late joiners are sized from
use super::*;
use crate::games::dead_mans_hand::betting::Blinds;
use crate::games::dead_mans_hand::ledger::Reason;

#[test]
fn at_the_start_the_average_is_everyone_s_stack() {
    for players in [vec![4, 1], vec![4, 1, 7, 2, 9]] {
        assert_eq!(started_game(&players).table_average(), 2000);
    }
}

#[test]
fn chips_in_the_pot_still_count() {
    let mut game = started_game(&[4, 1, 7]);
    let first = game.turn.unwrap();
    send(&mut game, first, json!({ "kind": "raise", "to": 500 })).unwrap();
    assert_eq!(game.table_average(), 2000);
}

#[test]
fn broke_players_count_as_seated() {
    let mut game = started_game(&[4, 1, 7, 2]);
    // One player hands everything they have to another
    let stack = game.stack_of(7);
    game.table
        .move_chips(Reason::Gift { from: 7, to: 4 }, stack)
        .unwrap();
    assert_eq!(game.stack_of(7), 0);
    assert_eq!(game.table_average(), 2000);
}

#[test]
fn the_average_rounds_down_to_whole_big_blinds() {
    let mut game = started_game(&[4, 1, 7]);
    // Someone takes 1,234 chips away with them, leaving 4,766 for three seats: 1,588 each
    game.table
        .move_chips(Reason::Leave { from: 7 }, 1234)
        .unwrap();
    assert_eq!(game.table_average(), 1580);
    // At 40/80 blinds that's 19 big blinds, 1,520
    game.blinds = Blinds { small: 40, big: 80 };
    assert_eq!(game.table_average(), 1520);
}

#[test]
fn chips_that_left_the_table_change_the_average() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    send(&mut game, order[0], json!({ "kind": "fold" })).unwrap();
    send(&mut game, order[1], json!({ "kind": "fold" })).unwrap();
    // One player leaves with 2,000 and the other two share 4,000
    game.player_left(order[0], &mut GameCtx::default());
    assert_eq!(game.table_average(), 2000);
}
