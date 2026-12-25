// Side pots
use super::*;
use crate::games::dead_mans_hand::ledger::Reason;
use crate::games::dead_mans_hand::pots::{Contribution, Pot, split_into_pots};
use crate::games::dead_mans_hand::state::Chips;

fn put_in(player: PlayerId, chips: Chips) -> Contribution {
    Contribution {
        player,
        chips,
        still_in: true,
    }
}

fn folded(player: PlayerId, chips: Chips) -> Contribution {
    Contribution {
        player,
        chips,
        still_in: false,
    }
}

fn pot(chips: Chips, eligible: &[PlayerId]) -> Pot {
    Pot {
        chips,
        eligible: eligible.to_vec(),
    }
}

#[test]
fn with_no_all_in_there_is_one_pot() {
    let pots = split_into_pots(&[put_in(1, 300), put_in(2, 300), folded(3, 20)]);
    assert_eq!(pots, [pot(620, &[1, 2])]);
}

#[test]
fn a_short_all_in_only_plays_for_what_it_matched() {
    let pots = split_into_pots(&[put_in(1, 100), put_in(2, 300), put_in(3, 300)]);
    assert_eq!(pots, [pot(300, &[1, 2, 3]), pot(400, &[2, 3])]);
}

#[test]
fn two_all_ins_of_different_sizes_make_two_side_pots() {
    let pots = split_into_pots(&[
        put_in(1, 50),
        put_in(2, 200),
        put_in(3, 500),
        put_in(4, 500),
    ]);
    assert_eq!(
        pots,
        [
            pot(200, &[1, 2, 3, 4]),
            pot(450, &[2, 3, 4]),
            pot(600, &[3, 4]),
        ]
    );
}

#[test]
fn all_ins_of_the_same_size_share_a_pot() {
    let pots = split_into_pots(&[put_in(1, 100), put_in(2, 100), put_in(3, 400)]);
    assert_eq!(pots, [pot(300, &[1, 2, 3]), pot(300, &[3])]);
}

#[test]
fn folded_chips_go_into_every_pot_they_reached() {
    // Player 4 put in 150 and folded: 100 to the main pot, 50 to the side pot
    let pots = split_into_pots(&[
        put_in(1, 100),
        put_in(2, 400),
        put_in(3, 400),
        folded(4, 150),
    ]);
    assert_eq!(pots, [pot(400, &[1, 2, 3]), pot(650, &[2, 3])]);
}

#[test]
fn the_pots_always_add_up_to_everything_put_in() {
    let contributions = [
        put_in(1, 30),
        folded(2, 500),
        put_in(3, 80),
        put_in(4, 80),
        folded(5, 10),
    ];
    let total: Chips = contributions.iter().map(|c| c.chips).sum();
    let pots = split_into_pots(&contributions);
    assert_eq!(pots.iter().map(|pot| pot.chips).sum::<Chips>(), total);
}

// Known cards for these players and the board, in place of the shuffled ones
fn deal(game: &mut DeadMansHand, hands: &[(PlayerId, &str)], board: &str) {
    let cards = |codes: &str| -> Vec<Card> {
        codes
            .split_whitespace()
            .map(|code| code.parse().unwrap())
            .collect()
    };
    for &(player, hole) in hands {
        game.hole_cards
            .insert(player, cards(hole).try_into().unwrap());
    }
    game.board = cards(board);
}

#[test]
fn a_short_stack_with_the_best_hand_wins_only_the_main_pot() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    // The button has 300 and goes all in, the other two call and keep betting
    game.table
        .move_chips(Reason::Leave { from: order[0] }, 1700)
        .unwrap();
    let all_in = json!({ "kind": "all_in" });
    send(&mut game, order[0], all_in).unwrap();
    send(&mut game, order[1], json!({ "kind": "call" })).unwrap();
    send(&mut game, order[2], json!({ "kind": "call" })).unwrap();
    // After the flop the two with chips bet 500 more each, then check down
    send(&mut game, order[1], json!({ "kind": "raise", "to": 500 })).unwrap();
    send(&mut game, order[2], json!({ "kind": "call" })).unwrap();
    // Aces for the short stack, kings beat queens for the side pot
    deal(
        &mut game,
        &[
            (order[0], "Ad As"),
            (order[1], "Kd Ks"),
            (order[2], "Qd Qs"),
        ],
        "2c 7h 9s 4d 3h",
    );
    while let Some(player) = game.turn {
        send(&mut game, player, json!({ "kind": "check" })).unwrap();
    }
    // The aces win the main pot, 300 from each. The kings put in 800 and win the 1,000 side pot
    assert_eq!(game.stack_of(order[0]), 900);
    assert_eq!(game.stack_of(order[1]), 2200);
    assert_eq!(game.stack_of(order[2]), 1200);
    assert_eq!(game.table.pot(), 0);
    assert!(game.table.chips_add_up());
}
