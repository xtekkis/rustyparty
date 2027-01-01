// Side pots in whole hands, with known cards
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

// Leaves this player with this many chips in all, counting any blind they've paid
fn give_total(game: &mut DeadMansHand, player: PlayerId, total: Chips) {
    let extra = game.stack_of(player) + game.bet_of(player) - total;
    game.table
        .move_chips(Reason::Leave { from: player }, extra)
        .unwrap();
}

// Known hole cards for these players, and all five shared cards, so the hand goes straight to
// the showdown once its betting is over
fn deal(game: &mut DeadMansHand, hands: &[(PlayerId, &str)], board: &str) {
    for &(player, hole) in hands {
        game.hole_cards
            .insert(player, cards(hole).try_into().unwrap());
    }
    game.board = cards(board);
}

// No straights or flushes on this board, so pairs decide it
const BOARD: &str = "2c 7d 9h Jc 4s";
const BEST_TO_WORST: [&str; 4] = ["Ad As", "Kd Ks", "Qd Qs", "3d 5h"];

// Four players with 100, 300, 600 and 2,000 all go all in. The seat with 2,000 gets 1,400 of
// it back, since nobody matched it. That leaves a main pot of 400 for everyone, a side pot of
// 600 for the three bigger stacks, and another of 600 for the two biggest
fn four_all_ins(ranks: [usize; 4]) -> Vec<Chips> {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    for (seat, total) in [100, 300, 600, 2000].into_iter().enumerate() {
        give_total(&mut game, order[seat], total);
    }
    let hands: Vec<(PlayerId, &str)> = (0..4)
        .map(|seat| (order[seat], BEST_TO_WORST[ranks[seat]]))
        .collect();
    deal(&mut game, &hands, BOARD);
    // After the big blind, round to them
    for seat in [3, 0, 1, 2] {
        act(&mut game, order[seat], kind("all_in"));
    }
    assert_eq!(game.table.pot(), 0);
    assert!(game.table.chips_add_up());
    // What each ends the hand with from the pots, leaving out chips from coming back
    order
        .iter()
        .map(|&player| {
            let mut comebacks = game.comebacks.iter();
            let revived = comebacks.find(|comeback| comeback.player == player);
            game.stack_of(player) - revived.map_or(0, |comeback| comeback.chips)
        })
        .collect()
}

#[test]
fn each_all_in_wins_only_the_pots_it_reached() {
    // The smallest stack has the best hand, then the next, and so on
    assert_eq!(four_all_ins([0, 1, 2, 3]), [400, 600, 600, 1400]);
}

#[test]
fn the_biggest_stack_with_the_best_hand_wins_every_pot() {
    assert_eq!(four_all_ins([3, 2, 1, 0]), [0, 0, 0, 3000]);
}

#[test]
fn a_middle_stack_can_win_the_main_pot_and_its_side_pot() {
    // The 300 stack is best: 400 and 600. The 600 stack beats the 2,000 for the last 600
    assert_eq!(four_all_ins([3, 0, 1, 2]), [0, 1000, 600, 1400]);
}

#[test]
fn a_short_stack_that_loses_takes_nothing_from_the_side_pots() {
    // Worst hand for the smallest stack. The 2,000 stack is best and takes all three pots
    assert_eq!(four_all_ins([3, 1, 2, 0]), [0, 0, 0, 3000]);
    // The 600 stack is best, so the 2,000 stack only gets its 1,400 back
    assert_eq!(four_all_ins([3, 1, 0, 2]), [0, 0, 1600, 1400]);
}

#[test]
fn chips_from_a_player_who_folded_still_go_into_the_side_pot() {
    let mut game = started_game(&[4, 1, 7, 2]);
    let order = from_the_button(&game);
    give_total(&mut game, order[0], 100);
    deal(
        &mut game,
        &[
            (order[0], BEST_TO_WORST[0]),
            (order[2], BEST_TO_WORST[1]),
            (order[3], BEST_TO_WORST[2]),
        ],
        BOARD,
    );
    act(&mut game, order[3], json!({ "kind": "raise", "to": 400 }));
    act(&mut game, order[0], kind("all_in"));
    // The small blind folds, leaving their 10 behind
    act(&mut game, order[1], kind("fold"));
    act(&mut game, order[2], kind("call"));
    // Main pot: 100 from each of three and the folded 10. Side pot: 300 from each of two
    assert_eq!(game.stack_of(order[0]), 310);
    assert_eq!(game.stack_of(order[1]), 1990);
    assert_eq!(game.stack_of(order[2]), 1600 + 600);
    assert_eq!(game.stack_of(order[3]), 1600);
    assert!(game.table.chips_add_up());
}
