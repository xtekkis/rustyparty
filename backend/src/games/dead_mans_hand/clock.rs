// The game length clock: the room sends a timer every minute, and the game counts them.
// The blinds go up with it
use std::time::Duration;

use super::DeadMansHand;
use super::betting::Blinds;
use crate::games::{GameCtx, TimerId};

// The one timer that repeats. Turn timers will use other ids
pub const MINUTE_TIMER: TimerId = 1;
const MINUTE: Duration = Duration::from_secs(60);

// The blinds double at each level: 10/20, 20/40, 40/80, 80/160, 160/320
const LEVELS: u32 = 5;

impl DeadMansHand {
    // The first minute starts with the game
    pub(super) fn start_clock(&mut self, ctx: &mut GameCtx) {
        ctx.start_background_timer(MINUTE_TIMER, MINUTE);
    }

    // Another minute has gone. The clock stops once the game length is reached
    pub(super) fn minute_passed(&mut self, ctx: &mut GameCtx) {
        if self.time_is_up() {
            return;
        }
        self.minutes_played += 1;
        if !self.time_is_up() {
            ctx.start_background_timer(MINUTE_TIMER, MINUTE);
        } else if !self.hand_running {
            // Between hands, so there's no hand to finish
            self.finished = true;
        }
    }

    // How long the game lasts, in whole minutes
    fn length_in_minutes(&self) -> u32 {
        u32::try_from(self.length.as_secs() / 60).unwrap_or(u32::MAX)
    }

    pub(super) fn minutes_left(&self) -> u32 {
        self.length_in_minutes().saturating_sub(self.minutes_played)
    }

    pub(super) fn time_is_up(&self) -> bool {
        self.minutes_left() == 0
    }

    // Each level lasts a fifth of the game: 4, 8 or 12 minutes
    fn minutes_per_level(&self) -> u32 {
        (self.length_in_minutes() / LEVELS).max(1)
    }

    // The level the clock has reached, from 0. The last one lasts until the end
    fn level(&self) -> u32 {
        (self.minutes_played / self.minutes_per_level()).min(LEVELS - 1)
    }

    // The blinds for the clock's level. Only taken at the start of a hand, so they never
    // change in the middle of one
    pub(super) fn blinds_for_now(&self) -> Blinds {
        Blinds {
            small: 10 << self.level(),
            big: 20 << self.level(),
        }
    }

    // Until the blinds go up, or none once they're at the last level. 0 when the clock has
    // reached a new level in the middle of a hand: they go up at the next one
    pub(super) fn minutes_to_next_level(&self) -> Option<u32> {
        let in_play = (self.blinds.big / 20).trailing_zeros();
        let level = self.level();
        if level > in_play {
            return Some(0);
        }
        let until = (level + 1) * self.minutes_per_level() - self.minutes_played;
        (level < LEVELS - 1).then_some(until)
    }
}
