import type { ReactNode } from 'react';
import { Screen } from '../primitives/Screen';
import { RoomCode, Wordmark } from '../primitives/Tile';
import { ActionTile, Button, Strip, TopBar } from '../primitives/Controls';
import { Countdown } from '../primitives/Countdown';
import { useKeys } from '../primitives/useKeys';
import { CODE_LETTERS, CodeSlots, LetterTray, ScannerFrame } from './Join';
import { LeaveControl, PlayerList, PointsStepper, QrFrame, ReadyRow } from './Lobby';
import { SettingsTile } from './Settings';
import { AvatarPicker, NicknameField } from './Profile';
import { GameCard } from './GameCard';
import { Champion, Scoreboard } from './Scoreboard';
import type { AvatarKind, GameOption, PlayerView, ScoreRow, World } from '../types';
import styles from './screens.module.css';

export interface HomeScreenProps { onCreate: () => void; onJoin: () => void; }
export function HomeScreen({ onCreate, onJoin }: HomeScreenProps) {
  return (
    <Screen centerGlance
      glance={<><Wordmark /><Strip center>Party games for the room you're in.</Strip></>}
      thumb={<div className={styles.buttons}><Button onClick={onCreate}>Create room</Button><Button variant="secondary" onClick={onJoin}>Join room</Button></div>} />
  );
}

export interface JoinCodeScreenProps {
  code: string;
  /** Server error, such as "No room with that code". */
  error?: string;
  /** Set while the server checks a full code. */
  checking?: boolean;
  onLetter: (letter: string) => void;
  onDelete: () => void;
  onScan: () => void;
  onBack: () => void;
}
/** Tap letters on the tray, or type them on a computer's keyboard (kit update 2). Pasting is handled by the app. */
export function JoinCodeScreen({ code, error, checking, onLetter, onDelete, onScan, onBack }: JoinCodeScreenProps) {
  useKeys((e) => {
    if (checking) return;
    if (e.key === 'Backspace') { e.preventDefault(); onDelete(); return; }
    if (e.key === 'Escape') { onBack(); return; }
    const letter = e.key.toUpperCase();
    if (letter.length === 1 && CODE_LETTERS.includes(letter)) onLetter(letter);
  });
  return (
    <Screen
      glance={<><h1 className={styles.joinTitle}>Enter the room code</h1>{/* wrong added in rustyparty */}<CodeSlots code={code} wrong={!!error} />
        <Strip tone={error ? 'alert' : 'default'} role={error ? 'alert' : 'status'}>{error ?? (checking ? 'Looking for that room' : 'Ask the host for the 4 letters.')}</Strip></>}
      thumb={<><LetterTray onLetter={onLetter} onDelete={onDelete} disabled={checking} />
        <div className={styles.backRow}><ActionTile icon="back" label="Back" aria-label="Back to home" onClick={onBack} /><Button variant="secondary" icon="scan" onClick={onScan}>Scan QR code</Button></div></>} />
  );
}

export interface ScanScreenProps {
  /** The live video element. */
  camera?: ReactNode;
  /** True when the camera is blocked or missing. */
  blocked?: boolean;
  onTypeCode: () => void;
  onBack: () => void;
}
export function ScanScreen({ camera, blocked, onTypeCode, onBack }: ScanScreenProps) {
  return (
    <Screen
      glance={<><h1 className={styles.joinTitle}>Scan the QR code</h1><Strip tone={blocked ? 'alert' : 'default'}>{blocked ? 'The camera is off. Type the code instead.' : "Point your camera at the code on the host's phone."}</Strip></>}
      thumb={<><ScannerFrame>{camera}</ScannerFrame><div className={styles.backRow}><ActionTile icon="back" label="Back" aria-label="Back to home" onClick={onBack} /><Button variant="secondary" onClick={onTypeCode}>Type the code</Button></div></>} />
  );
}

export interface ProfileScreenProps {
  code: string;
  nickname: string;
  avatar: AvatarKind | null;
  error?: string;
  onNickname: (value: string) => void;
  onAvatar: (value: AvatarKind | null) => void;
  onEnter: () => void;
  /** Back to home. Added in rustyparty, the same Back tile as the join screen. */
  onBack: () => void;
}
export function ProfileScreen({ code, nickname, avatar, error, onNickname, onAvatar, onEnter, onBack }: ProfileScreenProps) {
  return (
    <Screen
      glance={<><div className={styles.joinHead}><h1 className={styles.joinTitle}>Who's playing?</h1><span className={styles.small}><RoomCode code={code} /></span></div><NicknameField value={nickname} onChange={onNickname} error={error} /></>}
      thumb={<><AvatarPicker nickname={nickname} value={avatar} onChange={onAvatar} /><div className={styles.backRow}><ActionTile icon="back" label="Back" aria-label="Back to home" onClick={onBack} /><Button disabled={[...nickname.trim()].length === 0} onClick={onEnter}>Enter room</Button></div></>} />
  );
}

export interface LobbyScreenProps {
  code: string;
  qr: ReactNode;
  players: PlayerView[];
  meId: string;
  ready: boolean;
  /** Host only. Leave out for other players. */
  pointsToWin?: number;
  onPointsToWin?: (value: number) => void;
  onKick?: (id: string) => void;
  onBan?: (id: string) => void;
  onToggleReady: () => void;
  /** Added in rustyparty: a line under Ready, such as why no vote starts. */
  readyNote?: string;
  onCopy: () => void;
  onShare?: () => void;
  /** Added in rustyparty: makes the QR code a button, for showing it big. */
  onShowQr?: () => void;
  /** Shows the Leave tile at the top (added in rustyparty). While confirmingLeave is true it shows Leave and Stay instead, and nothing is sent until Leave. */
  confirmingLeave?: boolean;
  onLeave?: () => void;
  onLeaveConfirmed?: () => void;
  onLeaveCancelled?: () => void;
  /** Added in rustyparty: shows the host's Settings tile across from Leave. */
  onSettings?: () => void;
}
export function LobbyScreen({ code, qr, players, meId, ready, pointsToWin, onPointsToWin, onKick, onBan, onToggleReady, readyNote, onCopy, onShare, onShowQr, confirmingLeave, onLeave, onLeaveConfirmed, onLeaveCancelled, onSettings }: LobbyScreenProps) {
  // Changed in rustyparty: points to win moved into the settings card, so the Settings tile also marks the host
  const isHost = pointsToWin !== undefined || onSettings !== undefined;
  // Leaving is rare and hard to undo, so it sits on its own, away from Ready
  const leaveRow = onLeave ? (
    <LeaveControl asking={!!confirmingLeave} onAsk={onLeave} onStay={onLeaveCancelled ?? (() => {})} onLeave={onLeaveConfirmed ?? (() => {})} />
  ) : null;
  // Changed in rustyparty: Leave shares its row with the host's Settings tile, which steps aside while Leave asks
  const settingsTile = onSettings && !confirmingLeave ? <SettingsTile onClick={onSettings} /> : null;
  const topRow = leaveRow || settingsTile ? <div className={styles.topRow}>{leaveRow}{settingsTile}</div> : null;
  return (
    <Screen
      glance={<>{topRow}<div className={styles.lobbyHead}><RoomCode code={code} /><QrFrame onClick={onShowQr}>{qr}</QrFrame></div>{pointsToWin !== undefined ? <PointsStepper value={pointsToWin} onChange={onPointsToWin ?? (() => {})} /> : null}</>}
      thumb={<><PlayerList players={players} moderatorId={isHost ? meId : undefined} onKick={onKick} onBan={onBan} /><ReadyRow ready={ready} onToggleReady={onToggleReady} note={readyNote} onCopy={onCopy} onShare={onShare} /></>} />
  );
}

export interface RemovedScreenProps { kind: 'kicked' | 'banned'; onHome: () => void; }
export function RemovedScreen({ kind, onHome }: RemovedScreenProps) {
  return (
    <Screen centerGlance
      glance={<Strip center tone="default"><span className={styles.bigLine}>{kind === 'banned' ? 'You were banned from this room' : 'You were removed from the room'}</span></Strip>}
      thumb={<Button onClick={onHome}>Back to home</Button>} />
  );
}

export interface GameVoteScreenProps {
  games: GameOption[]; myVote?: string; seconds: number; votedCount: number; playerCount: number; onVote: (gameId: string) => void;
  /** Added in rustyparty: "Pick a deck" for the deck vote. */
  title?: string;
  /** From kit update 2: deck draws each option as a stack of cards. */
  variant?: 'game' | 'deck';
}
export function GameVoteScreen({ games, myVote, seconds, votedCount, playerCount, onVote, title = 'Pick a game', variant = 'game' }: GameVoteScreenProps) {
  // Games people can pick sit closest to the thumb.
  const ordered = [...games].sort((a, b) => Number(!!b.unavailableReason) - Number(!!a.unavailableReason));
  // From kit update 2: number keys vote, in the order the cards show, skipping games that don't fit
  const open = ordered.filter((g) => !g.unavailableReason);
  useKeys((e) => { const n = Number(e.key); if (n >= 1 && n <= open.length) onVote(open[n - 1].id); });
  return (
    <Screen
      glance={<><TopBar timer={<Countdown seconds={seconds} />}>{title}</TopBar><Strip>{votedCount} of {playerCount} voted</Strip></>}
      thumb={<div className={styles.games}>{ordered.map((g) => <GameCard key={g.id} game={g} variant={variant} selected={g.id === myVote} shortcut={g.unavailableReason ? undefined : open.indexOf(g) + 1} onSelect={() => onVote(g.id)} />)}</div>} />
  );
}

export interface VoteResultScreenProps { game?: GameOption; tie?: boolean; /** From kit update 2. */ variant?: 'game' | 'deck'; }
/** Which game won. With no game, nobody voted and the group returns to the lobby. */
export function VoteResultScreen({ game, tie, variant = 'game' }: VoteResultScreenProps) {
  if (!game) return <Screen centerGlance glance={<Strip center><span className={styles.bigLine}>Nobody voted. Back to the lobby.</span></Strip>} />;
  return (
    <Screen centerGlance
      glance={<><h1 className={styles.resultTitle}>{tie ? 'Tie! Picked at random.' : 'The room picked'}</h1><GameCard game={game} variant={variant} selected /></>} />
  );
}

export interface LateJoinScreenProps { world?: World; rows: ScoreRow[]; }
export function LateJoinScreen({ world = 'platform', rows }: LateJoinScreenProps) {
  return (
    <Screen world={world}
      glance={<Strip center><span className={styles.bigLine}>You'll join at the next round.</span></Strip>}
      thumb={<Scoreboard rows={rows} />} />
  );
}

export interface FinalResultsScreenProps {
  winner?: PlayerView;
  /** The game's closing line. Bad Takes passes the winning card. Without a winner: "Not enough players left". */
  line: string;
  rows: ScoreRow[];
  secondsToLobby: number;
}
export function FinalResultsScreen({ winner, line, rows, secondsToLobby }: FinalResultsScreenProps) {
  return (
    <Screen
      glance={<><Champion player={winner} title={winner ? `${winner.nickname} wins` : 'Game over'} /><Strip center>{line}</Strip></>}
      thumb={<><Scoreboard rows={rows} /><Strip center><b>Back to the lobby in {secondsToLobby}</b></Strip></>} />
  );
}
