// The game length clock: the room sends a timer every minute, and the game counts them
use std::time::Duration;

use super::DeadMansHand;
use crate::games::{GameCtx, TimerId};

// The one timer that repeats. Turn timers will use other ids
pub const MINUTE_TIMER: TimerId = 1;
const MINUTE: Duration = Duration::from_secs(60);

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
}
