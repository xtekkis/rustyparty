// Dead Man's Hand: no-limit Texas Hold'em with play chips, where going broke isn't the end
// The blinds, and what players can do on their turn
mod betting;
// Counting the minutes of the game
mod clock;
// Coming back after going broke
mod comeback;
// Shuffling and dealing the cards
mod dealing;
// Which hand wins
pub mod evaluator;
// Giving chips to another player
mod gifts;
// What a player has, and what one more shared card could give them
pub mod hint;
// Every move of chips, in order
pub mod ledger;
// The main pot and side pots
pub mod pots;
// Game length and the hand hint, as the host set them
pub mod settings;
// Showing the hands after the river, and who wins
mod showdown;
// What each phone is told
mod view;
// The table: who sits where, their chips and the pot
pub mod state;

#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use rand::rngs::StdRng;
use serde::Deserialize;
use serde_json::Value;

use betting::{Blinds, FIRST_BLINDS};
use clock::MINUTE_TIMER;
use comeback::Comeback;
use gifts::HeldGift;
use ledger::Reason;
use settings::{HandHint, SETTINGS, game_length, hand_hint};
use state::{Chips, Table};

use super::cards::{Card, Deck, shuffling_rng};
use super::{Game, GameCtx, GameError, GameInfo, PlayerId, Settings, TimerId};

const MIN_PLAYERS: usize = 2;
const MAX_PLAYERS: usize = 10;

// Phones send a UUID, 36 characters. Longer ids are refused, since the game keeps recent ones
const MAX_ACTION_ID_LENGTH: usize = 64;
// How many of each player's last action ids are kept to spot repeats
const RECENT_ACTION_IDS: usize = 16;

// Longer than Bad Takes' results, since there are stats to read
const RESULTS_DURATION: Duration = Duration::from_secs(20);

// Its entry for the vote. Not in GAMES until its screens can play it
pub fn info() -> GameInfo {
    GameInfo {
        id: "dead_mans_hand",
        name: "Dead Man's Hand",
        description: "Texas Hold'em for play chips. Go broke and you come back from the dead.",
        min_players: MIN_PLAYERS,
        max_players: MAX_PLAYERS,
        // No deck to pick, so no deck vote
        decks: &[],
        settings: SETTINGS,
        create,
    }
}

fn create(settings: &Settings, _deck: Option<&str>) -> Box<dyn Game> {
    Box::new(DeadMansHand::new(
        game_length(settings),
        hand_hint(settings),
        shuffling_rng(),
    ))
}

// What players can do, sent as {"kind": "fold", "action_id": "..."} and so on
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum Action {
    Fold,
    Check,
    Call,
    // To this many chips in all this round
    Raise { to: Chips },
    AllIn,
    // Turning your cards face up after everyone else folded
    Show,
    // I'm back: sitting out ends, and they're dealt in at the next hand
    Back,
    // A dead player's pick for who wins the hand they sit out
    SideBet { pick: PlayerId },
    // A watcher asking for a seat
    Join,
    // Some of your chips for another player
    Give { to: PlayerId, chips: Chips },
}

// The game at the table. Betting and hands come in the next steps
pub struct DeadMansHand {
    // How long until the last hand
    length: Duration,
    // Whole minutes gone since the game started, counted by the room's minute timer
    minutes_played: u32,
    // Between the blinds and the pot being paid
    hand_running: bool,
    // Time ran out and the last hand is over, or too few players are left
    finished: bool,
    // How much each player is told about their own cards
    hint: HandHint,
    table: Table,
    blinds: Blinds,
    // Set once the chips stop adding up, so the whole ledger is only logged once
    chips_are_off: bool,
    // Picks the first button and shuffles. Tests pass a seeded one
    rng: StdRng,
    // The cards not dealt yet this hand. Nobody ever sees them
    deck: Deck,
    // Each player's two cards this hand, for nobody else's eyes
    hole_cards: HashMap<PlayerId, [Card; 2]>,
    // The shared cards, face up: none, then the flop's three, then the turn and river
    board: Vec<Card>,
    // Who acts next. None when nobody can
    turn: Option<PlayerId>,
    // Counts every turn given, so each one's timer has its own id
    turn_number: u32,
    // The turn whose timer has been started
    timed_turn: u32,
    // Players whose phones have dropped, until they're back
    away: HashSet<PlayerId>,
    // Each player's turns that ran out in a row, until they act again
    timeouts_in_a_row: HashMap<PlayerId, u32>,
    // Dealt out of hands after too many timeouts. They keep their stack
    sitting_out: HashSet<PlayerId>,
    // Broke at the end of the last hand, so they sit this one out
    dead: HashSet<PlayerId>,
    // Who each dead player picked to win the hand they're sitting out
    side_bets: HashMap<PlayerId, PlayerId>,
    // Who won the pot or a share of it this hand, for the side bets
    pot_winners: HashSet<PlayerId>,
    // Who came back from the dead when the last hand ended
    comebacks: Vec<Comeback>,
    // Joined the room during the game: they see the table but have no seat yet
    watching: HashSet<PlayerId>,
    // Watchers who tapped Join table, in the order they tapped, seated at the next hand
    joining: Vec<PlayerId>,
    // Gifts made during this hand, sent when it ends
    held_gifts: Vec<HeldGift>,
    // Out of this hand
    folded: HashSet<PlayerId>,
    // What each player has put in during this betting round
    round_bets: HashMap<PlayerId, Chips>,
    // And during the whole hand, for the side pots
    hand_bets: HashMap<PlayerId, Chips>,
    // What everyone still in has to put in this round to stay in
    bet_to_match: Chips,
    // The smallest a raise can go up by: the last raise this round, at least the big blind
    min_raise: Chips,
    // Who has acted since the betting last opened, by the blinds or a full raise. They can't
    // raise again until someone raises in full
    acted: HashSet<PlayerId>,
    // Who took the pot this hand without a contest, so they may show their cards
    uncontested_winner: Option<PlayerId>,
    // Players whose cards everyone can see this hand
    shown: HashSet<PlayerId>,
    // Each player's last few action ids, oldest first
    recent_action_ids: HashMap<PlayerId, VecDeque<String>>,
}

impl DeadMansHand {
    // A game nobody has sat down at yet
    fn new(length: Duration, hint: HandHint, rng: StdRng) -> DeadMansHand {
        DeadMansHand {
            length,
            minutes_played: 0,
            hand_running: false,
            finished: false,
            hint,
            table: Table::default(),
            blinds: FIRST_BLINDS,
            chips_are_off: false,
            rng,
            deck: Deck::full(),
            hole_cards: HashMap::new(),
            board: Vec::new(),
            turn: None,
            turn_number: 0,
            timed_turn: 0,
            away: HashSet::new(),
            timeouts_in_a_row: HashMap::new(),
            sitting_out: HashSet::new(),
            dead: HashSet::new(),
            side_bets: HashMap::new(),
            pot_winners: HashSet::new(),
            comebacks: Vec::new(),
            watching: HashSet::new(),
            joining: Vec::new(),
            held_gifts: Vec::new(),
            folded: HashSet::new(),
            round_bets: HashMap::new(),
            hand_bets: HashMap::new(),
            bet_to_match: 0,
            min_raise: 0,
            acted: HashSet::new(),
            uncontested_winner: None,
            shown: HashSet::new(),
            recent_action_ids: HashMap::new(),
        }
    }

    // The pot has been paid. If time ran out during the hand, it was the last one
    pub(super) fn end_hand(&mut self) {
        self.hand_running = false;
        self.send_held_gifts();
        self.settle_side_bets();
        // Anyone left with no chips is dead, and sits out the next hand
        self.dead = self
            .table
            .seats()
            .iter()
            .filter(|seat| seat.stack() == 0)
            .map(|seat| seat.player)
            .collect();
        self.bring_everyone_back_if_stuck();
        if self.time_is_up() {
            self.finished = true;
        }
    }

    // A player sitting out is back. The hand being played goes on without them
    fn come_back(&mut self, player: PlayerId) -> Result<(), GameError> {
        if !self.sitting_out.remove(&player) {
            return Err(GameError {
                code: "not_sitting_out",
                message: "You're not sitting out",
            });
        }
        Ok(())
    }

    // Gone for good. In a hand they fold, and their chips in the pot stay there. Their stack
    // leaves the table with them, and so does their seat
    fn leave(&mut self, player: PlayerId) {
        self.watching.remove(&player);
        self.joining.retain(|&joiner| joiner != player);
        // Gifts to or from someone who's gone can't go through
        self.held_gifts
            .retain(|gift| gift.from != player && gift.to != player);
        if !self.table.seats().iter().any(|seat| seat.player == player) {
            return;
        }
        self.fold_out(player);
        let stack = self.stack_of(player);
        if stack > 0 {
            self.table
                .move_chips(Reason::Leave { from: player }, stack)
                .expect("their stack is theirs to take");
        }
        self.table.remove_seat(player);
        self.away.remove(&player);
        self.sitting_out.remove(&player);
        self.dead.remove(&player);
        self.side_bets.remove(&player);
        self.timeouts_in_a_row.remove(&player);
        // Nobody to play against. A dropped phone keeps its seat until the room gives up on it
        if self.table.seats().len() < MIN_PLAYERS {
            self.finished = true;
        }
    }

    // Whether this player gets cards in the next hand
    pub(super) fn dealt_in(&self, player: PlayerId) -> bool {
        !self.sitting_out.contains(&player) && !self.dead.contains(&player)
    }

    // The players dealt in, starting after the button and ending with it, the order cards and
    // blinds go round in
    pub(super) fn players_from_the_button(&self) -> Vec<PlayerId> {
        let Some(button) = self.table.button() else {
            return Vec::new();
        };
        let mut players = self.table.clockwise_after(button);
        players.retain(|&player| self.dealt_in(player));
        players
    }

    // Everything that happens before the first player acts. With fewer than two players to deal
    // in, there's no hand
    fn start_hand(&mut self) {
        self.folded.clear();
        self.board.clear();
        self.uncontested_winner = None;
        self.shown.clear();
        self.hand_bets.clear();
        self.hole_cards.clear();
        self.pot_winners.clear();
        self.seat_joiners();
        self.comebacks.clear();
        let seats = self.table.seats().iter();
        if seats.filter(|seat| self.dealt_in(seat.player)).count() < 2 {
            self.hand_running = false;
            return;
        }
        self.hand_running = true;
        let (sitting_out, dead) = (&self.sitting_out, &self.dead);
        self.table.move_button(&mut self.rng, |player| {
            !sitting_out.contains(&player) && !dead.contains(&player)
        });
        self.blinds = self.blinds_for_now();
        self.post_blinds();
        self.deal_hole_cards();
        self.first_turn_before_the_flop();
    }

    // What the player asked for. Every action carries an id the phone made up for it, so a
    // repeat of the same tap can be recognised
    fn act(
        &mut self,
        player: PlayerId,
        action: Value,
        _ctx: &mut GameCtx,
    ) -> Result<(), GameError> {
        let action_id = action.get("action_id").and_then(Value::as_str);
        let action_id = action_id.map(str::to_owned);
        let Ok(action) = serde_json::from_value::<Action>(action) else {
            return Err(GameError {
                code: "unknown_action",
                message: "That action doesn't exist in this game",
            });
        };
        let fits = |id: &String| (1..=MAX_ACTION_ID_LENGTH).contains(&id.len());
        let Some(action_id) = action_id.filter(fits) else {
            return Err(GameError {
                code: "bad_action_id",
                message: "Every action needs an action_id of up to 64 characters",
            });
        };
        // A double tap, or a resend after reconnecting, of something already done
        let recent = self.recent_action_ids.entry(player).or_default();
        if recent.contains(&action_id) {
            return Ok(());
        }
        let result = match action {
            Action::Fold => self.fold(player),
            Action::Check => self.check(player),
            Action::Call => self.call(player),
            Action::Raise { to } => self.raise(player, to),
            Action::AllIn => self.all_in(player),
            Action::Show => self.show(player),
            Action::Back => self.come_back(player),
            Action::SideBet { pick } => self.side_bet(player, pick),
            Action::Join => self.join_table(player),
            Action::Give { to, chips } => self.give(player, to, chips),
        };
        // Only what was done is remembered, so a refused action can be tried again
        if result.is_ok() {
            // They're here, so their timeouts start over
            self.timeouts_in_a_row.remove(&player);
            let recent = self.recent_action_ids.entry(player).or_default();
            if recent.len() == RECENT_ACTION_IDS {
                recent.pop_front();
            }
            recent.push_back(action_id);
        }
        result
    }

    // Runs after everything that happens in the game: a new turn gets its timer, and the
    // chips are checked
    fn settle(&mut self, ctx: &mut GameCtx) {
        self.time_the_turn(ctx);
        self.check_chips();
    }

    // The chips should always add up, so this
    // failing means there's a bug. The game goes on, and the log has every move to find it with
    fn check_chips(&mut self) {
        if !self.chips_are_off && !self.table.chips_add_up() {
            self.chips_are_off = true;
            tracing::error!("Dead Man's Hand chips don't add up: {:?}", self.table);
        }
    }
}

impl Game for DeadMansHand {
    fn start(&mut self, players: &[PlayerId], ctx: &mut GameCtx) {
        self.table.seat_everyone(players);
        self.start_clock(ctx);
        self.start_hand();
        self.settle(ctx);
    }

    fn handle_action(
        &mut self,
        player: PlayerId,
        action: Value,
        ctx: &mut GameCtx,
    ) -> Result<(), GameError> {
        let result = self.act(player, action, ctx);
        // Even when it was refused, which shouldn't have moved anything
        self.settle(ctx);
        result
    }

    fn handle_timer(&mut self, timer: TimerId, ctx: &mut GameCtx) {
        if timer == MINUTE_TIMER {
            self.minute_passed(ctx);
        } else if timer == self.turn_timer()
            && let Some(player) = self.turn
        {
            self.turn_timed_out(player);
        }
        self.settle(ctx);
    }

    // A late joiner watches until they take a seat
    fn player_joined(&mut self, player: PlayerId, ctx: &mut GameCtx) {
        let seated = self.table.seats().iter().any(|seat| seat.player == player);
        if !seated {
            self.watching.insert(player);
        }
        self.settle(ctx);
    }

    fn player_left(&mut self, player: PlayerId, ctx: &mut GameCtx) {
        self.leave(player);
        self.settle(ctx);
    }

    fn player_away(&mut self, player: PlayerId, ctx: &mut GameCtx) {
        self.went_away(player);
        self.settle(ctx);
    }

    // Back in time for their next turn's full 30 seconds. A turn already running keeps its
    // timer. If they sat out while the phone was down, coming back is like tapping I'm back
    fn player_back(&mut self, player: PlayerId, ctx: &mut GameCtx) {
        self.away.remove(&player);
        self.sitting_out.remove(&player);
        self.timeouts_in_a_row.remove(&player);
        self.settle(ctx);
    }

    fn view_for(&self, player: PlayerId) -> Value {
        self.view_of(player)
    }

    fn is_finished(&self) -> bool {
        self.finished
    }

    fn results_duration(&self) -> Duration {
        RESULTS_DURATION
    }
}
