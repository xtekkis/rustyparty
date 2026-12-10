// The lobby: ready, settings, kick and ban
use super::*;

#[test]
fn ready_only_changes_in_the_lobby() {
    let (mut room, mut phones) = room_with(&["Alex", "Sam", "Kim"]);
    room.state = RoomState::Voting {
        votes: HashMap::new(),
        number: 1,
        ends_at: Instant::now(),
        deck_for: None,
    };
    room.set_ready(1, true);
    assert_eq!(error_code(phones[0].try_recv().ok()), "not_in_lobby");
}

#[test]
fn points_to_win_only_change_in_the_lobby() {
    let mut room = Room::new("KXTP".to_string());
    let (connection, mut messages) = new_connection();
    let alex = room.add_player("Alex".to_string(), None, connection).id;

    room.state = RoomState::Voting {
        votes: HashMap::new(),
        number: 1,
        ends_at: Instant::now(),
        deck_for: None,
    };
    room.set_points_to_win(alex, 10);
    assert_eq!(error_code(messages.try_recv().ok()), "not_in_lobby");
    assert_eq!(room.settings.points_to_win, 7);

    room.state = RoomState::Lobby;
    room.set_points_to_win(alex, 10);
    assert_eq!(room.settings.points_to_win, 10);
}

#[tokio::test]
async fn only_the_host_can_kick() {
    let (room, _rooms) = spawn_room();
    join(&room, "Alex", None).await;
    let (sam, mut sam_messages) = join(&room, "Sam", None).await;
    let sam = sam.unwrap();
    // Skip Sam's welcome and lobby
    sam_messages.recv().await;
    sam_messages.recv().await;

    room.send(RoomCommand::Remove {
        player_id: sam,
        target_id: 1,
        ban: false,
    })
    .await;
    assert_eq!(error_code(sam_messages.recv().await), "not_host");
    assert_eq!(player_count(&room).await, 2);
}

#[test]
fn lobby_shows_ready_state() {
    let mut room = Room::new("KXTP".to_string());
    let alex = room.add_player("Alex".to_string(), None, test_sender()).id;
    room.add_player("Sam".to_string(), None, test_sender());
    room.player_mut(alex).expect("Alex is in the room").ready = true;

    let ServerMessage::Lobby { players, .. } = room.lobby_message() else {
        panic!("expected a lobby message");
    };
    let ready: Vec<bool> = players.iter().map(|player| player.ready).collect();
    assert_eq!(ready, [true, false]);
}

#[test]
fn the_lobby_shows_each_games_settings() {
    let mut room = Room::new("KXTP".to_string());
    let settings = |room: &Room| match room.lobby_message() {
        ServerMessage::Lobby { game_settings, .. } => serde_json::to_value(game_settings).unwrap(),
        _ => unreachable!("lobby_message makes a lobby message"),
    };
    // Until the host changes something, every setting is its game's default
    assert_eq!(
        settings(&room),
        json!({ "bad_takes": { "points_to_win": 7 } })
    );

    room.changed_settings
        .insert(("bad_takes", "points_to_win"), SettingValue::Number(10));
    assert_eq!(
        settings(&room),
        json!({ "bad_takes": { "points_to_win": 10 } })
    );

    // Games without settings are left out
    room.games = std::slice::from_ref(&DUMMY_INFO);
    assert_eq!(settings(&room), json!({}));
}

#[test]
fn the_host_changes_a_games_setting() {
    let mut room = Room::new("KXTP".to_string());
    let (connection, mut phone) = new_connection();
    let alex = room.add_player("Alex".to_string(), None, connection).id;
    room.set_game_setting(
        alex,
        "bad_takes",
        "points_to_win",
        &SettingInput::Number(10),
    );

    let game_settings = drain(&mut phone)
        .into_iter()
        .rev()
        .find_map(|message| match message {
            ServerMessage::Lobby { game_settings, .. } => Some(game_settings),
            _ => None,
        })
        .expect("everyone gets the new settings");
    assert_eq!(
        game_settings["bad_takes"]["points_to_win"],
        SettingValue::Number(10)
    );
}

#[test]
fn points_to_win_starts_at_7() {
    let room = Room::new("KXTP".to_string());
    assert_eq!(room.settings.points_to_win, 7);
}

#[test]
fn points_to_win_limits() {
    assert!(!is_valid_points_to_win(2));
    assert!(is_valid_points_to_win(3));
    assert!(is_valid_points_to_win(15));
    assert!(!is_valid_points_to_win(16));
}

#[test]
fn player_can_be_removed() {
    let mut room = Room::new("KXTP".to_string());
    let alex = room.add_player("Alex".to_string(), None, test_sender()).id;
    room.add_player("Sam".to_string(), None, test_sender());

    assert!(room.remove_player(alex));
    assert_eq!(room.players.len(), 1);
    assert!(!room.has_nickname("Alex"));
    assert!(!room.remove_player(alex));
}

#[test]
fn host_passes_to_next_earliest_player() {
    let mut room = Room::new("KXTP".to_string());
    let alex = room.add_player("Alex".to_string(), None, test_sender()).id;
    let sam = room.add_player("Sam".to_string(), None, test_sender()).id;
    let kim = room.add_player("Kim".to_string(), None, test_sender()).id;

    room.remove_player(kim);
    assert_eq!(room.host, Some(alex), "a guest leaving keeps the host");

    room.remove_player(alex);
    assert_eq!(room.host, Some(sam));

    room.remove_player(sam);
    assert_eq!(room.host, None, "an empty room has no host");
}

#[test]
fn kicked_player_is_told_and_can_rejoin() {
    let mut room = Room::new("KXTP".to_string());
    let (sender, mut receiver) = new_connection();
    let sam = room.add_player("Sam".to_string(), None, sender);
    let (sam_id, sam_token) = (sam.id, sam.token.clone());

    assert!(room.kick_player(sam_id));
    assert!(matches!(receiver.try_recv(), Ok(ServerMessage::Kicked)));
    assert!(room.players.is_empty());
    assert!(!room.is_banned(&sam_token));
    assert!(!room.kick_player(sam_id));
}

#[test]
fn banned_player_is_told_and_blocked() {
    let mut room = Room::new("KXTP".to_string());
    let (sender, mut receiver) = new_connection();
    let sam = room.add_player("Sam".to_string(), None, sender);
    let (sam_id, sam_token) = (sam.id, sam.token.clone());

    assert!(room.ban_player(sam_id));
    assert!(matches!(receiver.try_recv(), Ok(ServerMessage::Banned)));
    assert!(room.players.is_empty());
    assert!(room.is_banned(&sam_token));
    assert!(!room.is_banned("some-other-token"));
    assert!(!room.ban_player(sam_id));
}

// Carry out every reminder that's due by now
fn run_reminders(
    room: &mut Room,
    reminders: &mut mpsc::Receiver<RoomCommand>,
    me: &WeakSender<RoomCommand>,
) {
    while let Ok(reminder) = reminders.try_recv() {
        room.handle(reminder, me);
    }
}

#[tokio::test(start_paused = true)]
async fn an_away_host_hands_over_after_30_seconds() {
    let (mut room, _phones) = room_with(&["Alex", "Sam", "Kim"]);
    let (commands, mut reminders) = mpsc::channel(16);
    let me = commands.downgrade();
    let alex = room.players[0].sender.clone();
    room.disconnect(1, &alex, &me);

    tokio::time::sleep(HOST_AWAY_GRACE - Duration::from_secs(1)).await;
    run_reminders(&mut room, &mut reminders, &me);
    assert_eq!(room.host, Some(1), "not yet");
    tokio::time::sleep(Duration::from_secs(2)).await;
    run_reminders(&mut room, &mut reminders, &me);
    assert_eq!(room.host, Some(2));
}

#[tokio::test(start_paused = true)]
async fn a_host_back_in_time_stays_host() {
    let (mut room, _phones) = room_with(&["Alex", "Sam", "Kim"]);
    let (commands, mut reminders) = mpsc::channel(16);
    let me = commands.downgrade();
    let alex = room.players[0].sender.clone();
    let token = room.players[0].token.clone();
    room.disconnect(1, &alex, &me);
    tokio::time::sleep(Duration::from_secs(10)).await;
    room.reconnect(&token, test_sender());

    tokio::time::sleep(HOST_AWAY_GRACE).await;
    run_reminders(&mut room, &mut reminders, &me);
    assert_eq!(room.host, Some(1));
}

#[tokio::test(start_paused = true)]
async fn the_host_role_skips_players_who_are_away_too() {
    let (mut room, _phones) = room_with(&["Alex", "Sam", "Kim"]);
    let (commands, mut reminders) = mpsc::channel(16);
    let me = commands.downgrade();
    let sam = room.players[1].sender.clone();
    room.disconnect(2, &sam, &me);
    let alex = room.players[0].sender.clone();
    room.disconnect(1, &alex, &me);

    tokio::time::sleep(HOST_AWAY_GRACE + Duration::from_secs(1)).await;
    run_reminders(&mut room, &mut reminders, &me);
    assert_eq!(room.host, Some(3));
}

#[tokio::test(start_paused = true)]
async fn a_host_who_comes_back_late_is_a_regular_player() {
    let (mut room, _phones) = room_with(&["Alex", "Sam", "Kim"]);
    let (commands, mut reminders) = mpsc::channel(16);
    let me = commands.downgrade();
    let alex = room.players[0].sender.clone();
    let token = room.players[0].token.clone();
    room.disconnect(1, &alex, &me);
    tokio::time::sleep(HOST_AWAY_GRACE + Duration::from_secs(1)).await;
    run_reminders(&mut room, &mut reminders, &me);

    room.reconnect(&token, test_sender());
    assert_eq!(room.host, Some(2));
}

#[test]
fn a_leaving_host_hands_over_to_someone_connected() {
    let mut room = Room::new("KXTP".to_string());
    let alex = room.add_player("Alex".to_string(), None, test_sender()).id;
    let sam = room.add_player("Sam".to_string(), None, test_sender()).id;
    let kim = room.add_player("Kim".to_string(), None, test_sender()).id;
    room.player_mut(sam)
        .expect("Sam is here")
        .disconnected_since = Some(Instant::now());

    room.remove_player(alex);
    assert_eq!(room.host, Some(kim), "Sam's phone is down");
}
