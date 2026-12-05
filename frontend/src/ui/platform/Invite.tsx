import { useEffect, useRef, type ReactNode } from 'react';
import { ActionTile, Button } from '../primitives/Controls';
import { Screen } from '../primitives/Screen';
import { Tile } from '../primitives/Tile';
import { useKeys } from '../primitives/useKeys';
import type { World } from '../types';
import styles from './platform.module.css';

/** Opens the invite card during a game. It sits in the top bar, left of the timer. Restyled in kit update 2. */
export function InviteTile({ onClick }: { onClick: () => void }) {
  return <ActionTile icon="scan" label="Invite" aria-label="Invite players" className={styles.inviteTile} onClick={onClick} />;
}

export interface InviteCardProps {
  code: string;
  qr: ReactNode;
  /** The card takes the world it opens over. */
  world?: World;
  onClose: () => void;
  onCopy: () => void;
  /** Leave out where the phone has no share menu. Copy becomes the main button. */
  onShare?: () => void;
}
/** The full-screen invite: the code big enough to read across a room, the QR to scan, and the ways to send the link. Laid out as in kit update 2. */
export function InviteCard({ code, qr, world = 'platform', onClose, onCopy, onShare }: InviteCardProps) {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => { box.current?.focus(); }, []);
  // A modal layer: while the card is open, the screen behind it hears no keys
  useKeys((e) => { if (e.key === 'Escape') onClose(); }, true, 'modal');
  return (
    <div ref={box} tabIndex={-1} className={styles.overlay} role="dialog" aria-modal="true" aria-label="Invite players">
      <Screen world={world}
        glance={<><h1 className={styles.inviteTitle}>Invite players</h1>
          <div className={styles.inviteCode} role="img" aria-label={`Room code ${code}`}>{[...code].map((l, i) => <span key={i} aria-hidden="true"><Tile size="big" tilt={i}>{l}</Tile></span>)}</div>
          </>}
        thumb={<><div className={styles.inviteQr}>{qr}</div><div className={`${styles.inviteActions} ${onShare ? '' : styles.inviteNoShare}`}>
          <ActionTile icon="close" label="Close" onClick={onClose} />
          {onShare ? <ActionTile icon="copy" label="Copy" aria-label="Copy invite link" onClick={onCopy} /> : null}
          {onShare ? <Button icon="share" onClick={onShare}>Share</Button> : <Button icon="copy" onClick={onCopy}>Copy link</Button>}
        </div></>} />
    </div>
  );
}