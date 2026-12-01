import type { ReactNode } from 'react';
import { TileLoader } from './Controls';
import styles from './primitives.module.css';

export interface StatusBannerProps {
  children: ReactNode;
  /** info for news, success for a confirmation like "Invite link copied", alert for a server error. success from kit update 2. */
  tone?: 'info' | 'success' | 'alert';
  /** From kit update 2: shows the hopping tiles, for "Reconnecting…". */
  busy?: boolean;
}

/** A short banner at the top of any screen. The app decides how long it stays: 2.5 seconds for news, until fixed for Reconnecting. */
export function StatusBanner({ children, tone = 'info', busy }: StatusBannerProps) {
  return (
    <div role={tone === 'alert' ? 'alert' : 'status'} className={`${styles.banner} ${tone === 'alert' ? styles.alert : ''} ${tone === 'success' ? styles.bannerSuccess : ''}`}>
      {busy ? <TileLoader label="Working" /> : null}<span>{children}</span>
    </div>
  );
}