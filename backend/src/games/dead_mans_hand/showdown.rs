// The showdown: the hands still in after the river are turned face up, and the best one wins
use super::DeadMansHand;
use super::evaluator::{Hand, best_of};
use super::ledger::Reason;
use crate::games::PlayerId;
use crate::games::cards::Card;

impl DeadMansHand {
    // Every hand still in is shown, and the best five cards from each player's two and the
    // five shared ones take the pot
    pub(super) fn showdown(&mut self) {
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
        let Some(best) = contenders.iter().map(|(_, hand)| hand).max() else {
            return;
        };
        let Some(&(winner, _)) = contenders.iter().find(|(_, hand)| hand == best) else {
            return;
        };
        let pot = self.table.pot();
        self.table
            .move_chips(Reason::Win { to: winner }, pot)
            .expect("the pot holds exactly the pot");
    }

    // The best hand this player can make from their cards and the board
    fn best_hand(&self, player: PlayerId) -> Option<Hand> {
        let hole = self.hole_cards.get(&player)?;
        let cards: Vec<Card> = hole.iter().chain(&self.board).copied().collect();
        Some(best_of(&cards)?.hand)
    }
}
