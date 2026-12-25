// Splitting the chips bet in a hand into a main pot and side pots
use super::state::Chips;
use crate::games::PlayerId;

// What one player put in over the whole hand, and whether they're still in it
#[derive(Debug, Clone, Copy)]
pub struct Contribution {
    pub player: PlayerId,
    pub chips: Chips,
    pub still_in: bool,
}

// Chips that only some players can win: those still in who put in at least this pot's level
#[derive(Debug, PartialEq)]
pub struct Pot {
    pub chips: Chips,
    // In the order the contributions came in
    pub eligible: Vec<PlayerId>,
}

// The main pot first, then a side pot for each bigger all-in. Everyone pays into each pot up
// to its level, folded players too, but only players still in who reached it can win it.
// A player all in for less can't win chips they never matched
pub fn split_into_pots(contributions: &[Contribution]) -> Vec<Pot> {
    let mut levels: Vec<Chips> = contributions
        .iter()
        .filter(|contribution| contribution.still_in)
        .map(|contribution| contribution.chips)
        .collect();
    levels.sort_unstable();
    levels.dedup();

    let mut pots: Vec<Pot> = Vec::new();
    let mut below = 0;
    for level in levels {
        let chips = contributions
            .iter()
            .map(|contribution| contribution.chips.clamp(below, level) - below)
            .sum();
        let eligible = contributions
            .iter()
            .filter(|contribution| contribution.still_in && contribution.chips >= level)
            .map(|contribution| contribution.player)
            .collect();
        pots.push(Pot { chips, eligible });
        below = level;
    }
    // Folded chips above everyone still in go to the last pot, so none are lost
    let above: Chips = contributions
        .iter()
        .map(|contribution| contribution.chips.saturating_sub(below))
        .sum();
    if let Some(last) = pots.last_mut() {
        last.chips += above;
    }
    pots.retain(|pot| pot.chips > 0);
    pots
}
