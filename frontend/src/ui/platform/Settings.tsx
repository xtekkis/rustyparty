import { useEffect, useRef, type ReactNode } from 'react';
import { ActionTile, Button } from '../primitives/Controls';
import { Screen } from '../primitives/Screen';
import { useKeys } from '../primitives/useKeys';
import type { SettingsSectionView } from '../types';
import { PointsStepper } from './Lobby';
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

export interface ChoiceRowProps { label: string; value: string; choices: { id: string; name: string }[]; onChange: (id: string) => void; }
/** Added in rustyparty: pick one of a few choices, in the points stepper's panel. */
export function ChoiceRow({ label, value, choices, onChange }: ChoiceRowProps) {
  return (
    <div className={styles.choiceRow} role="radiogroup" aria-label={label}>
      <span>{label}</span>
      <span className={styles.choices}>
        {choices.map((choice) => <button key={choice.id} type="button" role="radio" aria-checked={choice.id === value} onClick={() => onChange(choice.id)}>{choice.name}</button>)}
      </span>
    </div>
  );
}

export interface SettingsSectionProps { section: SettingsSectionView; onChange: (setting: string, value: number | string) => void; }
/** Added in rustyparty: one game's settings: its name, then a stepper for each number and a row of choices for the rest. */
export function SettingsSection({ section, onChange }: SettingsSectionProps) {
  return (
    <section className={styles.settingsSection} aria-label={section.name}>
      <h2 className={styles.settingsGame}>{section.name}</h2>
      {section.settings.map((setting) => setting.kind === 'number'
        ? <PointsStepper key={setting.id} label={setting.name} value={setting.value} min={setting.min} max={setting.max} onChange={(value) => onChange(setting.id, value)} />
        : <ChoiceRow key={setting.id} label={setting.name} value={setting.value} choices={setting.choices} onChange={(value) => onChange(setting.id, value)} />)}
    </section>
  );
}
