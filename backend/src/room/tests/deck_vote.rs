// The deck vote that follows the game vote, for games with more than one deck
use super::*;

// A room where Bad Takes, with its two decks, is the only game
fn bad_takes_room(nicknames: &[&str]) -> (Room, Vec<UnboundedReceiver<ServerMessage>>) {
    let (mut room, phones) = room_with(nicknames);
    // Leaked so the game list lives as long as the room needs it
    room.games = Box::leak(Box::new([bad_takes()]));
    (room, phones)
}

// Everyone votes for Bad Takes, which ends the game vote
fn everyone_picks_bad_takes(room: &mut Room, me: &WeakSender<RoomCommand>) {
    start_vote(room, me);
    let ids: Vec<u32> = room.players.iter().map(|player| player.id).collect();
    for player_id in ids {
        room.vote(player_id, "bad_takes");
    }
    room.end_vote_if_everyone_voted(me);
}

// The deck in the last vote result and the prompt in the last game view this phone got
fn deck_and_prompt(phone: &mut UnboundedReceiver<ServerMessage>) -> (Option<String>, String) {
    let mut deck = None;
    let mut prompt = String::new();
    for message in drain(phone) {
        match message {
            ServerMessage::VoteResult {
                deck: Some(won), ..
            } => deck = Some(won),
            ServerMessage::GameView { view, .. } => {
                prompt = view["prompt"]["text"]
                    .as_str()
                    .unwrap_or_default()
                    .to_string();
            }
            _ => {}
        }
    }
    (deck, prompt)
}

fn has_prompt(deck: &deck::DeckFile, text: &str) -> bool {
    deck.prompts.iter().any(|prompt| prompt.text == text)
}

#[tokio::test]
async fn bad_takes_winning_opens_the_deck_vote() {
    let (mut room, mut phones) = bad_takes_room(&["Alex", "Sam", "Kim"]);
    let (_commands, me) = test_me();
    everyone_picks_bad_takes(&mut room, &me);
    assert!(matches!(
        room.state,
        RoomState::Voting {
            deck_for: Some("bad_takes"),
            ..
        }
    ));

    // The game's result comes first, then the decks to pick from
    let messages = drain(&mut phones[0]);
    let result = messages
        .iter()
        .position(|message| matches!(message, ServerMessage::VoteResult { deck: None, .. }))
        .expect("the game's result");
    let decks = messages
        .iter()
        .rposition(|message| {
            matches!(
                message,
                ServerMessage::VoteState {
                    deck_for: Some("bad_takes"),
                    ..
                }
            )
        })
        .expect("the deck vote");
    assert!(result < decks);
    let ServerMessage::VoteState { options, .. } = &messages[decks] else {
        unreachable!("found above");
    };
    let decks: Vec<(&str, bool)> = options
        .iter()
        .map(|option| (option.id, option.family_friendly))
        .collect();
    assert_eq!(
        decks,
        [("starter", false), ("family", true), ("spicy", false)]
    );
}

#[tokio::test]
async fn the_deck_that_wins_is_dealt() {
    let (mut room, mut phones) = bad_takes_room(&["Alex", "Sam", "Kim"]);
    let (_commands, me) = test_me();
    everyone_picks_bad_takes(&mut room, &me);
    for player_id in [1, 2] {
        room.vote_deck(player_id, "spicy");
    }
    room.end_vote_if_everyone_voted(&me);
    assert!(
        matches!(room.state, RoomState::Voting { .. }),
        "Kim hasn't picked"
    );
    room.vote_deck(3, "starter");
    room.end_vote_if_everyone_voted(&me);

    assert!(matches!(room.state, RoomState::InGame { .. }));
    let (deck, prompt) = deck_and_prompt(&mut phones[1]);
    assert_eq!(deck.as_deref(), Some("spicy"));
    assert!(has_prompt(deck::spicy_deck(), &prompt), "{prompt}");
}

#[tokio::test]
async fn nobody_picking_a_deck_starts_with_the_starter() {
    let (mut room, mut phones) = bad_takes_room(&["Alex", "Sam", "Kim"]);
    let (_commands, me) = test_me();
    everyone_picks_bad_takes(&mut room, &me);
    // Time runs out with no deck votes
    room.end_vote(&me);

    assert!(matches!(room.state, RoomState::InGame { .. }));
    let (deck, prompt) = deck_and_prompt(&mut phones[0]);
    assert_eq!(deck.as_deref(), Some("starter"));
    assert!(has_prompt(deck::starter_deck(), &prompt), "{prompt}");
}

#[tokio::test]
async fn the_game_votes_time_limit_doesnt_end_the_deck_vote() {
    let (mut room, _phones) = bad_takes_room(&["Alex", "Sam", "Kim"]);
    let (_commands, me) = test_me();
    everyone_picks_bad_takes(&mut room, &me);

    // The game vote was number 1, its reminder arrives during the deck vote
    room.handle(RoomCommand::VoteTimeout { number: 1 }, &me);
    assert!(matches!(
        room.state,
        RoomState::Voting {
            deck_for: Some(_),
            ..
        }
    ));
}

#[tokio::test]
async fn deck_votes_only_count_in_the_deck_vote() {
    let (mut room, mut phones) = bad_takes_room(&["Alex", "Sam", "Kim"]);
    let (_commands, me) = test_me();
    start_vote(&mut room, &me);
    drain(&mut phones[0]);
    room.vote_deck(1, "spicy");
    assert_eq!(
        error_code(phones[0].try_recv().ok()),
        "not_voting_for_a_deck"
    );

    for player_id in [1, 2, 3] {
        room.vote(player_id, "bad_takes");
    }
    room.end_vote_if_everyone_voted(&me);
    drain(&mut phones[0]);
    room.vote(1, "bad_takes");
    assert_eq!(error_code(phones[0].try_recv().ok()), "voting_for_a_deck");
    room.vote_deck(1, "mild");
    assert_eq!(error_code(phones[0].try_recv().ok()), "unknown_deck");
}
