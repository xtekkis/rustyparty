// Hole cards and the deck order never reach anyone who shouldn't see them
use super::*;

// Cards this viewer must not see: everyone else's hole cards that weren't shown, and every card
// still in the deck
fn secrets(game: &DeadMansHand, viewer: PlayerId) -> Vec<Card> {
    let mut secrets: Vec<Card> = game
        .hole_cards
        .iter()
        .filter(|&(&player, _)| player != viewer && !game.shown.contains(&player))
        .flat_map(|(_, hole)| hole.iter().copied())
        .collect();
    let dealt: Vec<Card> = game.hole_cards.values().flatten().copied().collect();
    let mut deck = Deck::full();
    while let Some(card) = deck.deal() {
        if !dealt.contains(&card) && !game.board.contains(&card) {
            secrets.push(card);
        }
    }
    secrets
}

// Fails if anything sent to this viewer names one of their secret cards
fn assert_nothing_leaks(game: &DeadMansHand, viewer: PlayerId, sent: &str, moment: &str) {
    for card in secrets(game, viewer) {
        let code = format!("\"{card}\"");
        assert!(!sent.contains(&code), "{card} reached {viewer} {moment}");
    }
}

// Every phone's view, and everything broadcast, checked for every viewer
fn check_everyone(game: &DeadMansHand, players: &[PlayerId], ctx: &GameCtx, moment: &str) {
    let broadcast = Value::Array(ctx.outgoing.clone()).to_string();
    // 9 isn't at the table, like a late joiner watching
    for &viewer in players.iter().chain([&9]) {
        let view = game.view_for(viewer).to_string();
        assert_nothing_leaks(game, viewer, &view, moment);
        assert_nothing_leaks(game, viewer, &broadcast, moment);
    }
}

// A mix of actions so hands end in showdowns and all-ins. In timid hands everyone folds to a
// bet, so those end without a showdown
fn next_action(game: &DeadMansHand, player: PlayerId, step: usize, timid: bool) -> Value {
    let owes = game.bet_of(player) < game.bet_to_match;
    if timid && owes {
        return json!({ "kind": "fold" });
    }
    match step % 7 {
        3 if owes => json!({ "kind": "fold" }),
        5 => json!({ "kind": "raise", "to": game.bet_to_match + game.min_raise }),
        6 if step.is_multiple_of(3) => json!({ "kind": "all_in" }),
        _ if owes => json!({ "kind": "call" }),
        _ => json!({ "kind": "check" }),
    }
}

#[test]
fn no_phone_ever_learns_a_card_it_shouldnt() {
    let players = [4, 1, 7, 2];
    let (mut fold_wins, mut showdowns) = (0, 0);
    for seed in 0..30 {
        let mut game = started_with_seed(&players, seed);
        let mut ctx = GameCtx::default();
        check_everyone(&game, &players, &ctx, "after the deal");
        let mut step = seed as usize;
        while let Some(player) = game.turn {
            step += 1;
            ctx = GameCtx::default();
            let action = next_action(&game, player, step, seed % 2 == 0);
            let tried = action.clone();
            let refused = game.handle_action(player, with_id(action), &mut ctx);
            if refused.is_err() {
                // A raise they couldn't afford, so they call or check instead
                let owes = game.bet_of(player) < game.bet_to_match;
                let fallback = json!({ "kind": if owes { "call" } else { "check" } });
                game.handle_action(player, with_id(fallback), &mut ctx)
                    .unwrap();
            }
            let moment = format!("after {tried}, seed {seed}");
            check_everyone(&game, &players, &ctx, &moment);
        }
        // Once it's over, only shown hands are face up, and the deck still isn't
        check_everyone(&game, &players, &ctx, &format!("at the end, seed {seed}"));
        if game.uncontested_winner.is_some() {
            fold_wins += 1;
        } else {
            showdowns += 1;
        }
    }
    // The hands really did end both ways
    assert!(
        fold_wins > 0 && showdowns > 0,
        "{fold_wins} fold wins, {showdowns} showdowns"
    );
}

#[test]
fn folded_hands_stay_hidden_through_the_showdown() {
    let mut game = started_game(&[4, 1, 7]);
    let order = from_the_button(&game);
    send(&mut game, order[0], json!({ "kind": "fold" })).unwrap();
    while let Some(player) = game.turn {
        let owes = game.bet_of(player) < game.bet_to_match;
        let kind = if owes { "call" } else { "check" };
        send(&mut game, player, json!({ "kind": kind })).unwrap();
    }
    assert!(!game.shown.contains(&order[0]));
    for viewer in [order[1], order[2], 9] {
        let view = game.view_for(viewer).to_string();
        for card in game.hole_cards[&order[0]] {
            assert!(!view.contains(&format!("\"{card}\"")));
        }
    }
}
