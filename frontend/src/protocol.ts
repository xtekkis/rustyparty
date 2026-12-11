// Every message between a phone and the server, matching backend/src/protocol.rs.
// Ids are numbers, and a field the server can leave empty is null

// Messages from the phone to the server
export type ClientMessage =
  | { type: 'join'; room: string; nickname: string; avatar: string | null; token: string | null }
  | { type: 'set_avatar'; avatar: string | null }
  | { type: 'ready'; ready: boolean }
  | { type: 'vote'; game: string }
  | { type: 'vote_deck'; deck: string }
  // One of the five reaction words, while the game takes them
  | { type: 'react'; reaction: 'ha' | 'oof' | 'yes' | 'ew' | 'wow' }
  | { type: 'room_settings'; points_to_win: number }
  // The host changes one of a game's settings: a number, or the id of a choice
  | { type: 'game_setting'; game: string; setting: string; value: number | string }
  | { type: 'game_action'; action: unknown }
  | { type: 'kick'; player_id: number }
  | { type: 'ban'; player_id: number }
  | { type: 'leave' }

// A player as everyone in the lobby sees them
export interface LobbyPlayer {
  id: number
  nickname: string
  avatar: string | null
  ready: boolean
  connected: boolean
  // Seconds a disconnected player has left to come back
  reconnect_in: number | null
  // Games won since they joined the room, shown under their name in the lobby
  wins: number
}

// A game players can vote for
export interface VoteOption {
  id: string
  name: string
  description: string
  min_players: number
  max_players: number
  // False when the room has too few or too many players for it
  available: boolean
  // A deck that's fine for kids. Always false for games
  family_friendly: boolean
}

// Room settings the host can change
export interface RoomSettings {
  points_to_win: number
}

// Which part of its cycle a room is in
export type RoomPhase = 'lobby' | 'voting' | 'in_game' | 'results'

// Messages from the server to the phone. A game's view and events are its own,
// so they're unknown here and each game reads them with its own types
export type ServerMessage =
  // settings_info: what each game's part of the host's settings sheet holds. It never changes
  | { type: 'welcome'; player_id: number; token: string; settings_info: GameSettingsInfo[] }
  // Sent again every time phase changes, so the latest lobby message says where the room is
  | {
      type: 'lobby'
      players: LobbyPlayer[]
      host: number | null
      settings: RoomSettings
      phase: RoomPhase
      // The running game's id, while the room is in a game or showing its results
      game: string | null
      // False when no game fits the players here, so Ready can say why no vote starts
      game_fits: boolean
      // Each game's settings as the host left them, by game id then setting id: a number, or a choice's id
      game_settings: Record<string, Record<string, number | string>>
    }
  // votes: game or deck id to the ids of the players who voted for it. deck_for: the game whose
  // deck is being picked, null in the game vote
  | { type: 'vote_state'; options: VoteOption[]; votes: Record<string, number[]>; ends_in: number; deck_for: string | null }
  // deck: the deck that won, null at the end of the game vote
  | { type: 'vote_result'; game: string; deck: string | null; tie_break: boolean }
  // ends_in: seconds left on the game's latest timer
  | { type: 'game_view'; view: unknown; ends_in: number | null }
  | { type: 'game_event'; event: unknown }
  // Someone reacted. Drawn from step 230
  | { type: 'reaction'; player: number; reaction: 'ha' | 'oof' | 'yes' | 'ew' | 'wow' }
  | { type: 'results'; ends_in: number }
  | { type: 'error'; code: string; message: string }
  | { type: 'replaced' }
  | { type: 'kicked' }
  | { type: 'banned' }
  // Some of this connection's messages were dropped for coming too fast. Not an answer to anything
  | { type: 'slow_down' }

// POST /rooms
export interface CreateRoomResponse {
  code: string
}

// GET /rooms/{code}
export interface RoomInfo {
  code: string
  players: number
}

// The body of every HTTP error
export interface HttpError {
  code: string
  message: string
}

// A game's part of the host's settings sheet: its name and what can be changed
export interface GameSettingsInfo {
  game: string
  name: string
  settings: SettingInfo[]
}

// One setting: a whole number from min to max, or one of a few named choices
export interface SettingInfo {
  id: string
  name: string
  description: string
  kind:
    | { type: 'number'; min: number; max: number; default: number }
    | { type: 'choice'; choices: { id: string; name: string }[]; default: string }
}
