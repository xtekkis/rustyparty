// Dealing the hole cards
use super::*;
use std::collections::HashSet;

// The players in the order they're dealt to, starting after the button
fn deal_order(game: &DeadMansHand) -> Vec<PlayerId> {
    (1..=game.table.seats().len())
        .filter_map(|steps| game.table.seat_after_button(steps))
        .map(|seat| seat.player)
        .collect()
}

#[test]
fn everyone_gets_two_cards_nobody_else_has() {
    for players in [vec![1, 2], (1..=10).collect()] {
        let game = started_game(&players);
        let dealt: HashSet<Card> = game.hole_cards.values().flatten().copied().collect();
        assert_eq!(dealt.len(), players.len() * 2);
        for player in &players {
            assert!(game.hole_cards.contains_key(player));
        }
        // The rest stay in the deck
        assert_eq!(game.deck.len(), 52 - players.len() * 2);
    }
}

#[test]
fn cards_go_one_at_a_time_round_the_table_from_after_the_button() {
    let mut game = started_game(&[4, 1, 7]);
    // Known luck for the next hand, so this test can shuffle the same deck
    game.rng = StdRng::seed_from_u64(7);
    let mut deck = Deck::shuffled(&mut StdRng::seed_from_u64(7));
    game.start_hand();
    let order = deal_order(&game);
    let first: Vec<Card> = order.iter().map(|_| deck.deal().unwrap()).collect();
    let second: Vec<Card> = order.iter().map(|_| deck.deal().unwrap()).collect();
    for (seat, player) in order.iter().enumerate() {
        assert_eq!(game.hole_cards[player], [first[seat], second[seat]]);
    }
}

#[test]
fn each_hand_is_a_fresh_shuffle() {
    let mut game = started_game(&[1, 2]);
    let first = game.hole_cards.clone();
    game.start_hand();
    assert_ne!(game.hole_cards, first);
    assert_eq!(game.deck.len(), 48);
}
