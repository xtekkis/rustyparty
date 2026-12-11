import { useEffect, useRef, type ReactNode } from 'react';
import { ActionTile, Button } from '../primitives/Controls';
import { Screen } from '../primitives/Screen';
import { useKeys } from '../primitives/useKeys';
import styles from './platform.module.css';

/** Added in rustyparty: opens the host's game settings. It sits in the lobby's top row, across from Leave. */
export function SettingsTile({ onClick }: { onClick: () => void }) {
  return <ActionTile compact icon="settings" label="Settings" aria-label="Game settings" onClick={onClick} />;
}

export interface SettingsCardProps {
  onClose: () => void;
  /** A section for each game that has settings. */
  children?: ReactNode;
}
/** Added in rustyparty: the host's settings for each game, over the lobby like the invite card. Escape closes it. */
export function SettingsCard({ onClose, children }: SettingsCardProps) {
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => { box.current?.focus(); }, []);
  // A modal layer: while the card is open, the lobby behind it hears no keys
  useKeys((e) => { if (e.key === 'Escape') onClose(); }, true, 'modal');
  return (
    <div ref={box} tabIndex={-1} className={styles.overlay} role="dialog" aria-modal="true" aria-label="Game settings">
      <Screen
        glance={<h1 className={styles.inviteTitle}>Game settings</h1>}
        thumb={<>{children}<Button onClick={onClose}>Done</Button></>} />
    </div>
  );
}
