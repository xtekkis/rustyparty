import type { ReactNode } from 'react';
import { Screen } from '../primitives/Screen';
import { Button, TileLoader } from '../primitives/Controls';
import type { World } from '../types';
import styles from './screens.module.css';

export interface MessageScreenProps {
  world?: World;
  title: string;
  body?: ReactNode;
  /** Shows the hopping tiles, for waits like "Getting your seat back". */
  busy?: boolean;
  action?: { label: string; onClick: () => void };
  secondary?: { label: string; onClick: () => void };
}
/** From kit update 2: a full screen with one message, for states between screens. One button at most, at the bottom. */
export function MessageScreen({ world = 'platform', title, body, busy, action, secondary }: MessageScreenProps) {
  return (
    <Screen world={world} centerGlance
      glance={<div className={styles.message} role={busy ? 'status' : undefined}>
        {busy ? <span className={styles.messageLoader}><TileLoader label={title} /></span> : null}
        <h1 className={styles.messageTitle}>{title}</h1>
        {body ? <p className={styles.messageBody}>{body}</p> : null}
      </div>}
      thumb={action || secondary ? <div className={styles.buttons}>
        {action ? <Button onClick={action.onClick}>{action.label}</Button> : null}
        {secondary ? <Button variant="secondary" onClick={secondary.onClick}>{secondary.label}</Button> : null}
      </div> : undefined} />
  );
}
