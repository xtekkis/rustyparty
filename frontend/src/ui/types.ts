export type AvatarKind = 'fox' | 'cat' | 'owl' | 'bear' | 'frog';
/** A registered world. Each game adds its own theme to tokens.json and its name here. */
export type World = 'platform' | 'bad-takes';
export interface PlayerView {
  id: string;
  nickname: string;
  /** null or missing shows the initials square. */
  avatar?: AvatarKind | null;
  isHost?: boolean;
  ready?: boolean;
  /** false shows the player faded with the reconnect countdown. */
  connected?: boolean;
  reconnectSeconds?: number;
  /** From kit update 2: games won since the room opened. Shown in the lobby when above 0. */
  wins?: number;
}
export interface ScoreRow { player: PlayerView; score: number; gained?: boolean; }
export interface GameOption {
  id: string;
  name: string;
  description: string;
  /** The game's own world paints its card. */
  world?: World;
  voters: PlayerView[];
  /** Text shown when the game does not fit the player count. Makes the card unselectable. */
  unavailableReason?: string;
  /** Added in rustyparty: a short tag beside the name, like "Family friendly" on a deck. */
  tag?: string;
}
/** From kit update 2: a reaction floating up, with who sent it. */
export interface Reaction { id: string; kind: ReactionKind; player: PlayerView; }
export type ReactionKind = 'ha' | 'oof' | 'yes' | 'ew' | 'wow';
/** Added in rustyparty: one setting in the host's settings card, with its current value. */
export type SettingView =
  | { id: string; name: string; kind: 'number'; value: number; min: number; max: number }
  | { id: string; name: string; kind: 'choice'; value: string; choices: { id: string; name: string }[] };
/** Added in rustyparty: a game's section of the settings card. */
export interface SettingsSectionView { id: string; name: string; settings: SettingView[]; }
