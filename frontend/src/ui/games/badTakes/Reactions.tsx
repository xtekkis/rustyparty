// From kit update 2: the reaction tray and the reactions floating over the screen
import type { Reaction, ReactionKind } from '../../types';
import { Avatar } from '../../primitives/Avatar';
import styles from './badTakes.module.css';

export const REACTIONS: { kind: ReactionKind; label: string; name: string }[] = [
  { kind: 'ha', label: 'HA!', name: 'Laugh' },
  { kind: 'oof', label: 'OOF', name: 'Oof' },
  { kind: 'yes', label: 'YES', name: 'Yes' },
  { kind: 'ew', label: 'EW', name: 'Ew' },
  { kind: 'wow', label: '?!', name: 'What' },
];
const labelOf = (k: ReactionKind) => REACTIONS.find((r) => r.kind === k)?.label ?? '';

export interface ReactionTrayProps { onReact: (kind: ReactionKind) => void; disabled?: boolean; }
/** Five word tiles for everyone but the judge, while cards are read and picked. The server limits how often each player can send. */
export function ReactionTray({ onReact, disabled }: ReactionTrayProps) {
  return (
    <div className={styles.tray} role="group" aria-label="React">
      {REACTIONS.map((r, i) => <button key={r.kind} type="button" className={styles.react} style={{ ['--tilt' as string]: `${[-2, 1.5, -1, 2, -1.5][i]}deg` }} disabled={disabled} aria-label={r.name} onClick={() => onReact(r.kind)}>{r.label}</button>)}
    </div>
  );
}

const lane = (id: string) => { let h = 7; for (const c of id) h = (h * 131 + c.charCodeAt(0) * 17) % 9973; return h; };

/** Reactions floating up over the screen. Pass the last few seconds of reactions; the app removes each after 2 seconds. With reduced motion they sit still in a column. */
export function ReactionLayer({ reactions }: { reactions: Reaction[] }) {
  return (
    <div className={styles.layer} aria-live="polite" aria-relevant="additions">
      {reactions.slice(-8).map((r) => {
        const h = lane(r.id);
        return (
          <span key={r.id} className={styles.floater} style={{ ['--x' as string]: `${8 + ((h * 37) % 62)}%`, ['--tilt' as string]: `${(h % 9) - 4}deg`, animationDelay: `${-(h % 5) * 120}ms` }}>
            <Avatar nickname={r.player.nickname} kind={r.player.avatar} size="xs" />
            <span>{labelOf(r.kind)}</span>
            <span className={styles.srOnly}>from {r.player.nickname}</span>
          </span>
        );
      })}
    </div>
  );
}
