// Reactions during a game: checked, paced and sent to everyone
use super::*;

// Bad Takes with Alex judging and both answers in the bag, so Sam and Kim can react
fn room_reading() -> (
    Room,
    Vec<UnboundedReceiver<ServerMessage>>,
    mpsc::Sender<RoomCommand>,
    WeakSender<RoomCommand>,
) {
    let (mut room, mut phones) = room_with(&["Alex", "Sam", "Kim"]);
    let (commands, me) = test_me();
    room.start_game(&bad_takes(), None, &me);
    for player_id in [2, 3] {
        let (_, view) = game_messages(&mut phones[player_id as usize - 1]);
        play_first_cards(&mut room, player_id, &view, &me);
    }
    for phone in &mut phones {
        drain(phone);
    }
    (room, phones, commands, me)
}

// The reactions this phone got, as who sent them and the word
fn reactions(phone: &mut UnboundedReceiver<ServerMessage>) -> Vec<(u32, &'static str)> {
    drain(phone)
        .into_iter()
        .filter_map(|message| match message {
            ServerMessage::Reaction { player, reaction } => Some((player, reaction)),
            _ => None,
        })
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_reaction_goes_to_everyone_with_who_sent_it() {
    let (mut room, mut phones, _commands, _me) = room_reading();
    room.react(2, "ha");
    for phone in &mut phones {
        assert_eq!(reactions(phone), [(2, "ha")]);
    }
}

#[tokio::test(start_paused = true)]
async fn the_judges_reaction_is_dropped_quietly() {
    let (mut room, mut phones, _commands, _me) = room_reading();
    room.react(1, "ha");
    // No reaction for anyone, and no error banner for the judge
    for phone in &mut phones {
        assert!(drain(phone).is_empty());
    }
}

#[tokio::test(start_paused = true)]
async fn only_the_five_words_go_out() {
    let (mut room, mut phones, _commands, _me) = room_reading();
    room.react(2, "lol");
    assert_eq!(error_code(phones[1].try_recv().ok()), "unknown_reaction");
    assert!(reactions(&mut phones[0]).is_empty());
}

#[tokio::test(start_paused = true)]
async fn each_player_reacts_at_most_once_a_second() {
    let (mut room, mut phones, _commands, _me) = room_reading();
    room.react(2, "ha");
    // Too soon: dropped without an error
    room.react(2, "wow");
    // Kim's pace is her own
    room.react(3, "ew");
    assert_eq!(reactions(&mut phones[0]), [(2, "ha"), (3, "ew")]);
    let sam_errors = drain(&mut phones[1])
        .into_iter()
        .filter(|message| matches!(message, ServerMessage::Error { .. }))
        .count();
    assert_eq!(sam_errors, 0, "no error for Sam either");

    tokio::time::sleep(REACTION_GAP).await;
    room.react(2, "yes");
    assert_eq!(reactions(&mut phones[0]), [(2, "yes")]);
}

#[tokio::test(start_paused = true)]
async fn a_late_tap_while_cards_are_played_is_dropped_quietly() {
    let (mut room, mut phones) = room_with(&["Alex", "Sam", "Kim"]);
    let (_commands, me) = test_me();
    room.start_game(&bad_takes(), None, &me);
    for phone in &mut phones {
        drain(phone);
    }
    // Sam's tray was still up a moment after the round moved on
    room.react(2, "ha");
    for phone in &mut phones {
        assert!(drain(phone).is_empty());
    }
}

#[test]
fn a_tap_after_the_game_is_dropped_quietly() {
    let (mut room, mut phones) = room_with(&["Alex", "Sam", "Kim"]);
    room.react(2, "ha");
    for phone in &mut phones {
        assert!(drain(phone).is_empty());
    }
}
