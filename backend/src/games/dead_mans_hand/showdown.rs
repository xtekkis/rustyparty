// The showdown: the hands still in after the river are turned face up, and the best one wins
use super::DeadMansHand;
use super::evaluator::{Hand, best_of};
use super::ledger::Reason;
use super::pots::{Contribution, split_into_pots};
use super::state::Chips;
use crate::games::PlayerId;
use crate::games::cards::Card;

impl DeadMansHand {
    // Every hand still in is shown. Each pot goes to the best five cards, from a player's two
    // and the five shared ones, among the players who can win that pot
    pub(super) fn showdown(&mut self) {
        self.return_uncalled_bet();
        let Some(button) = self.table.button() else {
            return;
        };
        // From the player after the button, the order a tied pot's odd chip is given in
        let contenders: Vec<(PlayerId, Hand)> = self
            .table
            .clockwise_after(button)
            .into_iter()
            .filter(|&player| self.still_in(player))
            .filter_map(|player| Some((player, self.best_hand(player)?)))
            .collect();
        let players = contenders.iter().map(|(player, _)| *player);
        self.shown.extend(players);
        let contributions: Vec<Contribution> = self
            .table
            .clockwise_after(button)
            .into_iter()
            .map(|player| Contribution {
                player,
                chips: self.hand_bets.get(&player).copied().unwrap_or_default(),
                still_in: self.still_in(player),
            })
            .collect();
        for pot in split_into_pots(&contributions) {
            let can_win = contenders
                .iter()
                .filter(|(player, _)| pot.eligible.contains(player));
            let Some(best) = can_win.clone().map(|(_, hand)| hand).max() else {
                continue;
            };
            // Equal hands share the pot. Chips that don't divide go one each to the tied
            // players, starting with the first after the button
            let winners: Vec<PlayerId> = can_win
                .filter(|(_, hand)| hand == best)
                .map(|(player, _)| *player)
                .collect();
            let count = Chips::try_from(winners.len()).expect("at most 10 players");
            let (share, mut left_over) = (pot.chips / count, pot.chips % count);
            for &winner in &winners {
                let odd_chip = left_over.min(1);
                left_over -= odd_chip;
                let chips = share + odd_chip;
                if chips > 0 {
                    self.table
                        .move_chips(Reason::Win { to: winner }, chips)
                        .expect("the pots add up to the pot");
                }
            }
        }
        // Every bet has been paid out
        self.round_bets.clear();
        self.end_hand();
    }

    // The best hand this player can make from their cards and the board
    fn best_hand(&self, player: PlayerId) -> Option<Hand> {
        let hole = self.hole_cards.get(&player)?;
        let cards: Vec<Card> = hole.iter().chain(&self.board).copied().collect();
        Some(best_of(&cards)?.hand)
    }
}
