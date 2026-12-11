import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react';
import { Avatar } from '../primitives/Avatar';
import { ActionTile, Button } from '../primitives/Controls';
import { Icon } from '../primitives/Icon';
import type { PlayerView } from '../types';
import styles from './platform.module.css';

export interface PlayerListProps {
  players: PlayerView[];
  /** Host only: shows Kick and Ban on every other player. */
  moderatorId?: string;
  onKick?: (id: string) => void;
  /** Runs after the host confirms. */
  onBan?: (id: string) => void;
}

/** Everyone in the room. It scrolls once the room fills up. Ban asks once before it runs. */
export function PlayerList({ players, moderatorId, onKick, onBan }: PlayerListProps) {
  const [confirming, setConfirming] = useState<string | null>(null);
  return (
    <div className={styles.list} tabIndex={0} aria-label="Players">
      {players.map((p) => {
        const offline = p.connected === false;
        // From kit update 2: games won since the room opened
        const wins = p.wins ?? 0;
        const canModerate = moderatorId !== undefined && p.id !== moderatorId;
        return (
          <div key={p.id} className={styles.row}>
            <Avatar nickname={p.nickname} kind={p.avatar} dimmed={offline} />
            <div className={styles.name}>
              <span className={offline ? styles.fadedName : ''}>{p.nickname}</span>
              {p.isHost ? <span className={styles.host}>Host</span> : null}
              {p.ready ? <span className={styles.tick} role="img" aria-label="Ready"><Icon name="tick" /></span> : null}
              {wins > 0 && !offline && confirming !== p.id ? <small className={styles.wins}>{wins === 1 ? '1 win' : `${wins} wins`}</small> : null}
              {offline ? <small className={styles.nameNote}>Reconnecting{p.reconnectSeconds != null ? `, ${p.reconnectSeconds}s` : ''}</small> : null}
              {confirming === p.id ? <small className={styles.nameNote}>Can't rejoin</small> : null}
            </div>
            {canModerate ? (
              <div className={styles.mods}>
                {confirming === p.id ? (
                  <>
                    <button type="button" className={`${styles.mod} ${styles.modYes}`} aria-label={`Yes, ban ${p.nickname}`} onClick={() => { setConfirming(null); onBan?.(p.id); }}>Ban</button>
                    <button type="button" className={styles.mod} aria-label={`Keep ${p.nickname}`} onClick={() => setConfirming(null)}>Keep</button>
                  </>
                ) : (
                  <>
                    <button type="button" className={styles.mod} aria-label={`Kick ${p.nickname}`} onClick={() => onKick?.(p.id)}>Kick</button>
                    <button type="button" className={styles.mod} aria-label={`Ban ${p.nickname}`} onClick={() => setConfirming(p.id)}>Ban</button>
                  </>
                )}
              </div>
            ) : null}
          </div>
        );
      })}
    </div>
  );
}

export interface PointsStepperProps { value: number; min?: number; max?: number; onChange: (value: number) => void; /** Changed in rustyparty: any number setting, not only points to win. */ label?: string; }
/** The host's points-to-win setting, 3 to 15. Changed in rustyparty: with label, any whole-number setting. */
export function PointsStepper({ value, min = 3, max = 15, onChange, label }: PointsStepperProps) {
  return (
    <div className={styles.points}>
      <span>{label ?? 'Points to win'}</span>
      <span className={styles.step}>
        <button type="button" aria-label={label ? `Lower ${label.toLowerCase()}` : 'Fewer points'} disabled={value <= min} onClick={() => onChange(value - 1)}>&minus;</button>
        <b aria-live="polite">{value}</b>
        <button type="button" aria-label={label ? `Raise ${label.toLowerCase()}` : 'More points'} disabled={value >= max} onClick={() => onChange(value + 1)}>+</button>
      </span>
    </div>
  );
}

export interface ReadyRowProps {
  ready: boolean;
  onToggleReady: () => void;
  onCopy: () => void;
  /** Leave out on phones without a share menu. Ready grows to fill the space. */
  onShare?: () => void;
  /** Added in rustyparty: a line under Ready in place of Tap to undo, such as why no vote starts. */
  note?: string;
}
/** Ready with the invite actions beside it, in thumb reach. */
export function ReadyRow({ ready, onToggleReady, onCopy, onShare, note }: ReadyRowProps) {
  return (
    <div className={`${styles.readyRow} ${onShare ? '' : styles.noShare}`}>
      <Button variant={ready ? 'success' : 'primary'} aria-pressed={ready} sublabel={note ?? (ready ? 'Tap to undo' : undefined)} onClick={onToggleReady}>Ready</Button>
      <ActionTile icon="copy" label="Copy" aria-label="Copy invite link" onClick={onCopy} />
      {onShare ? <ActionTile icon="share" label="Share" aria-label="Share invite link" onClick={onShare} /> : null}
    </div>
  );
}

/** The white square a QR code needs. Pass the QR as an svg child. */
export interface QrFrameProps { children: ReactNode; /** Makes the QR a button that opens the invite card. */ onClick?: () => void; }
/** The white square a QR code needs. With onClick it shows an enlarge mark and opens the invite card (kit update 2). */
export function QrFrame({ children, onClick }: QrFrameProps) {
  if (!onClick) return <div className={styles.qr}>{children}</div>;
  return (
    <button type="button" className={`${styles.qr} ${styles.qrButton}`} aria-label="Show the invite card" onClick={onClick}>
      {children}<span className={styles.qrBadge} aria-hidden="true"><Icon name="expand" /></span>
    </button>
  );
}

export interface LeaveControlProps {
  /** True while it asks "Leave the room?". The lobby owns it, so the phone's back gesture can ask too. */
  asking: boolean;
  onAsk: () => void;
  onStay: () => void;
  onLeave: () => void;
}
/** From kit update 2: a rare action, kept at the top, away from Ready. The first tap asks, the second leaves. Asking resets after 5 seconds. */
export function LeaveControl({ asking, onAsk, onStay, onLeave }: LeaveControlProps) {
  // Changed in rustyparty: driven by the lobby instead of its own state, and the timer is cleared when asking ends
  const stay = useRef(onStay);
  useLayoutEffect(() => { stay.current = onStay; });
  useEffect(() => {
    if (!asking) return;
    const timer = window.setTimeout(() => stay.current(), 5000);
    return () => window.clearTimeout(timer);
  }, [asking]);
  if (!asking) return <div className={styles.leaveRow}><ActionTile compact icon="back" label="Leave" onClick={onAsk} /></div>;
  return (
    <div className={styles.leaveRow} role="group" aria-label="Leave the room?">
      <span className={styles.leaveAsk}>Leave the room?</span>
      <ActionTile compact tone="accent" icon="back" label="Leave" onClick={onLeave} />
      <ActionTile compact icon="close" label="Stay" onClick={onStay} />
    </div>
  );
}