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
        for pot in split_into_pots(&self.contributions(false)) {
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
            self.pot_winners.extend(&winners);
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

    // What everyone put in this hand, from the player after the button round to the button,
    // then anyone who left the table with chips in the pot. Without this round's bets, when
    // they're still in front of the seats
    pub(super) fn contributions(&self, without_this_round: bool) -> Vec<Contribution> {
        let Some(button) = self.table.button() else {
            return Vec::new();
        };
        let mut players = self.table.clockwise_after(button);
        let mut gone: Vec<PlayerId> = self
            .hand_bets
            .keys()
            .copied()
            .filter(|player| !players.contains(player))
            .collect();
        gone.sort_unstable();
        players.extend(gone);
        players
            .into_iter()
            .map(|player| {
                let put_in = self.hand_bets.get(&player).copied().unwrap_or_default();
                let this_round = without_this_round.then(|| self.bet_of(player));
                Contribution {
                    player,
                    chips: put_in - this_round.unwrap_or_default(),
                    still_in: self.still_in(player),
                }
            })
            .collect()
    }

    // The best hand this player can make from their cards and the board
    fn best_hand(&self, player: PlayerId) -> Option<Hand> {
        let hole = self.hole_cards.get(&player)?;
        let cards: Vec<Card> = hole.iter().chain(&self.board).copied().collect();
        Some(best_of(&cards)?.hand)
    }
}
