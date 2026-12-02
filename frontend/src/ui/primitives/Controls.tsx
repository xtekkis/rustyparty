import type { ButtonHTMLAttributes, ReactNode } from 'react';
import { Icon, type IconName } from './Icon';
import styles from './primitives.module.css';

export interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: 'primary' | 'secondary' | 'success';
  /** A small second line, such as "Tap to undo". */
  sublabel?: string;
  icon?: IconName;
}

/** The large thumb button. One primary per screen. Disabled reads as a waiting slot, not a faded button. */
export function Button({ variant = 'primary', sublabel, icon, children, className, ...rest }: ButtonProps) {
  return (
    <button type="button" {...rest} className={`${styles.button} ${styles[variant]} ${className ?? ''}`}>
      {icon ? <Icon name={icon} className={styles.buttonIcon} /> : null}
      {children}
      {sublabel ? <small className={styles.sublabel}>{sublabel}</small> : null}
    </button>
  );
}

export interface ActionTileProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  icon: IconName;
  label: string;
  /** From kit update 2: icon and word side by side, for rare actions like Leave. */
  compact?: boolean;
  /** From kit update 2. */
  tone?: 'default' | 'accent';
}

/** A small labelled action that sits beside a Button. */
export function ActionTile({ icon, label, compact, tone = 'default', className, ...rest }: ActionTileProps) {
  return (
    <button type="button" {...rest} className={`${styles.actionTile} ${compact ? styles.compact : ''} ${tone === 'accent' ? styles.actionAccent : ''} ${className ?? ''}`}>
      <Icon name={icon} /><span>{label}</span>
    </button>
  );
}

export interface StripProps { children: ReactNode; tone?: 'default' | 'alert'; center?: boolean; role?: string; }

/** The solid strip that small text sits on. Small text never sits directly on the dots. */
export function Strip({ children, tone = 'default', center, role }: StripProps) {
  return <p role={role} className={`${styles.strip} ${tone === 'alert' ? styles.alert : ''} ${center ? styles.textCenter : ''}`}>{children}</p>;
}

export interface TopBarProps { children: ReactNode; timer?: ReactNode; /** From kit update 2: sits between the title and the timer, such as the Invite tile. */ extra?: ReactNode; }

/** The first row of a screen: a title or the judge, then any extra tile, with the timer on the right. */
export function TopBar({ children, timer, extra }: TopBarProps) {
  return (
    <div className={styles.topBar}>
      <div className={styles.topLead}>{typeof children === 'string' ? <h1 className={styles.title}>{children}</h1> : children}</div>
      {extra || timer ? <div className={styles.topEnd}>{extra}{timer}</div> : null}
    </div>
  );
}

/** From kit update 2: three tiles that take turns to hop. For waits the person can't speed up. */
export function TileLoader({ label = 'Loading' }: { label?: string }) {
  return <span className={styles.loader} role="status" aria-label={label}><i /><i /><i /></span>;
}