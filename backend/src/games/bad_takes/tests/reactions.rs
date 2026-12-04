// Who may react: everyone seated but the judge, while the answers are read and judged
use super::*;

#[test]
fn nobody_reacts_while_cards_are_played() {
    let game = started_game(&[1, 2, 3]);
    assert!(
        [1, 2, 3]
            .iter()
            .all(|&player| !game.accepts_reaction(player))
    );
}

#[test]
fn everyone_but_the_judge_reacts_while_answers_are_read_and_judged() {
    let mut game = started_game(&[1, 2, 3]);
    let mut ctx = GameCtx::default();
    everyone_submits(&mut game, &mut ctx);
    assert_eq!(game.phase, Phase::Reading);
    let judge = game.judge.expect("a round has a judge");
    for player in [1, 2, 3] {
        assert_eq!(game.accepts_reaction(player), player != judge);
    }

    pull_and_show_all(&mut game, &mut ctx);
    assert_eq!(game.phase, Phase::Judging);
    for player in [1, 2, 3] {
        assert_eq!(game.accepts_reaction(player), player != judge);
    }
}

#[test]
fn someone_without_a_seat_cant_react() {
    let mut game = started_game(&[1, 2, 3]);
    // 4 joined late and waits for the next round, 99 isn't in the game at all
    game.player_joined(4, &mut GameCtx::default());
    everyone_submits(&mut game, &mut GameCtx::default());
    assert!(!game.accepts_reaction(4));
    assert!(!game.accepts_reaction(99));
}
