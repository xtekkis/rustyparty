// Split pots and odd chips in whole hands, with known cards
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::state::Chips;

fn cards(codes: &str) -> Vec<Card> {
    codes
        .split_whitespace()
        .map(|code| code.parse().unwrap())
        .collect()
}

fn act(game: &mut DeadMansHand, player: PlayerId, action: Value) {
    send(game, player, action).unwrap();
}

fn kind(name: &str) -> Value {
    json!({ "kind": name })
}

fn raise(to: Chips) -> Value {
    json!({ "kind": "raise", "to": to })
}

// Leaves this player with this many chips in all, counting any blind they've paid
fn give_total(game: &mut DeadMansHand, player: PlayerId, total: Chips) {
    let extra = game.stack_of(player) + game.bet_of(player) - total;
    game.table
        .move_chips(Reason::Leave { from: player }, extra)
        .unwrap();
}

// Known hole cards, and all five shared cards, so the hand goes straight to the showdown once
// its betting is over
fn deal(game: &mut DeadMansHand, hands: [(PlayerId, &str); 4], board: &str) {
    for (player, hole) in hands {
        game.hole_cards
            .insert(player, cards(hole).try_into().unwrap());
    }
    game.board = cards(board);
}

// A pair of kings with an ace beats a pair of queens on this board, and two of them tie
const BOARD: &str = "Ks 7d 9h 2c 4s";
const TOP: &str = "Ah Kd";
const ALSO_TOP: &str = "Ac Kh";
const SECOND: &str = "Qd Qs";
const LAST: &str = "3d 5h";

fn stacks(game: &DeadMansHand, order: &[PlayerId]) -> Vec<Chips> {
    order.iter().map(|&player| game.stack_of(player)).collect()
}

#[test]
fn a_short_stack_can_tie_for_the_main_pot_and_miss_the_side_pot() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    give_total(&mut game, order[0], 100);
    give_total(&mut game, order[1], 600);
    give_total(&mut game, order[2], 600);
    deal(
        &mut game,
        [
            (order[0], TOP),
            (order[1], ALSO_TOP),
            (order[2], SECOND),
            (order[3], LAST),
        ],
        BOARD,
    );
    act(&mut game, order[3], kind("fold"));
    for seat in [0, 1, 2] {
        act(&mut game, order[seat], kind("all_in"));
    }
    // The 300 main pot splits 150 each. The 1,000 side pot is the small blind's alone
    assert_eq!(stacks(&game, &order), [150, 1150, 0, 2000]);
    assert!(game.table.chips_add_up());
}

#[test]
fn the_odd_chip_skips_players_who_lost() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    // The small blind and the last seat tie, the button loses and the big blind folds
    deal(
        &mut game,
        [
            (order[0], SECOND),
            (order[1], TOP),
            (order[2], LAST),
            (order[3], ALSO_TOP),
        ],
        BOARD,
    );
    act(&mut game, order[3], raise(41));
    act(&mut game, order[0], kind("call"));
    act(&mut game, order[1], kind("call"));
    act(&mut game, order[2], kind("fold"));
    // 41 from three and the big blind's 20 is 143: 71 each, and the odd chip goes to the
    // small blind, the first winner after the button
    assert_eq!(stacks(&game, &order), [1959, 2031, 1980, 2030]);
}

#[test]
fn the_odd_chip_goes_round_past_the_end_of_the_table() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    // The button and the seat before it tie. Counting from after the button, the seat before
    // it comes first, so it gets the odd chip and the button doesn't
    deal(
        &mut game,
        [
            (order[0], TOP),
            (order[1], SECOND),
            (order[2], LAST),
            (order[3], ALSO_TOP),
        ],
        BOARD,
    );
    act(&mut game, order[3], raise(41));
    act(&mut game, order[0], kind("call"));
    act(&mut game, order[1], kind("call"));
    act(&mut game, order[2], kind("fold"));
    assert_eq!(stacks(&game, &order), [2030, 1959, 1980, 2031]);
}

#[test]
fn an_odd_main_pot_can_split_while_the_side_pot_does_not() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    // The button has 101, so the main pot can't split evenly
    give_total(&mut game, order[0], 101);
    deal(
        &mut game,
        [
            (order[0], TOP),
            (order[1], LAST),
            (order[2], SECOND),
            (order[3], ALSO_TOP),
        ],
        BOARD,
    );
    act(&mut game, order[3], raise(151));
    act(&mut game, order[0], kind("all_in"));
    act(&mut game, order[1], kind("fold"));
    act(&mut game, order[2], kind("call"));
    // Main pot: 101 from three and the small blind's 10 is 313. The button and the last seat
    // tie: 156 each and the odd chip to the last seat, the first of them after the button.
    // Side pot: 50 from each of the two who put in 151, won by the last seat
    assert_eq!(stacks(&game, &order), [156, 1990, 1849, 2106]);
    assert!(game.table.chips_add_up());
}

#[test]
fn when_everyone_ties_everyone_gets_their_own_chips_back() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    for (seat, total) in [100, 300, 600, 2000].into_iter().enumerate() {
        give_total(&mut game, order[seat], total);
    }
    // A straight to the ace on the board, which nobody can beat
    deal(
        &mut game,
        [
            (order[0], "2c 3d"),
            (order[1], "4h 5s"),
            (order[2], "7c 8d"),
            (order[3], "2h 3h"),
        ],
        "10h Jd Qc Ks Ac",
    );
    for seat in [3, 0, 1, 2] {
        act(&mut game, order[seat], kind("all_in"));
    }
    assert_eq!(stacks(&game, &order), [100, 300, 600, 2000]);
}
