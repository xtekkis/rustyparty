// The game's timers: the game length clock, which the room sends every minute and the game
// counts, and the blinds that go up with it. And the timer for each turn
use std::time::Duration;

use super::DeadMansHand;
use super::betting::Blinds;
use crate::games::{GameCtx, PlayerId, TimerId};

// The one timer that repeats
pub const MINUTE_TIMER: TimerId = 1;
// Each turn's timer has its own id from here up, so one for an old turn is ignored
const TURN_TIMERS_FROM: TimerId = 1000;
pub const TURN_TIME: Duration = Duration::from_secs(30);
// A dropped phone gets less, so it never holds the table up for long
pub const AWAY_TURN_TIME: Duration = Duration::from_secs(10);
// Turns run out this many times in a row and the player sits out from the next hand
const TIMEOUTS_TO_SIT_OUT: u32 = 3;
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

    // A turn that hasn't been timed yet gets its 30 seconds, or 10 if that player's phone has
    // dropped. It's the countdown phones show
    pub(super) fn time_the_turn(&mut self, ctx: &mut GameCtx) {
        let Some(player) = self.turn else {
            return;
        };
        if self.timed_turn != self.turn_number {
            self.timed_turn = self.turn_number;
            let time = if self.away.contains(&player) {
                AWAY_TURN_TIME
            } else {
                TURN_TIME
            };
            ctx.start_timer(self.turn_timer(), time);
        }
    }

    // A phone dropped. If it's their turn, it gets a new, shorter timer, and the old one is
    // ignored when it goes off
    pub(super) fn went_away(&mut self, player: PlayerId) {
        self.away.insert(player);
        if self.turn == Some(player) {
            self.turn_number = self.turn_number.wrapping_add(1);
        }
    }

    // The id of the timer for the turn being played now
    pub(super) fn turn_timer(&self) -> TimerId {
        TURN_TIMERS_FROM.wrapping_add(self.turn_number)
    }

    // Time's up for the player whose turn it is: they check if they can, or fold. Three times in
    // a row and they sit out from the next hand
    pub(super) fn turn_timed_out(&mut self, player: PlayerId) {
        let result = if self.bet_of(player) < self.bet_to_match {
            self.fold(player)
        } else {
            self.check(player)
        };
        if let Err(error) = result {
            tracing::warn!("A timed-out turn couldn't act: {}", error.code);
        }
        let timeouts = self.timeouts_in_a_row.entry(player).or_default();
        *timeouts += 1;
        if *timeouts >= TIMEOUTS_TO_SIT_OUT {
            self.sitting_out.insert(player);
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
