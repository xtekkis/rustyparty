import { Avatar } from '../primitives/Avatar';
import type { GameOption } from '../types';
import styles from './platform.module.css';

export interface GameCardProps {
  game: GameOption;
  selected?: boolean;
  onSelect?: () => void;
  /** From kit update 2: deck draws a stack of cards behind it, for the deck vote. */
  variant?: 'game' | 'deck';
  /** From kit update 2: shown on a computer, where number keys vote. */
  shortcut?: number;
}

/** A game or deck on the vote screen, painted in that game's own world. Voters appear on it live. */
export function GameCard({ game, selected, onSelect, variant = 'game', shortcut }: GameCardProps) {
  if (game.unavailableReason) {
    return (
      <button type="button" className={`${styles.game} ${styles.gameOff}`} disabled aria-disabled="true">
        <span className={styles.gameOffName}>{game.name}: {game.unavailableReason}</span>
      </button>
    );
  }
  return (
    <button type="button" data-theme={game.world} aria-pressed={selected} onClick={onSelect} className={`${styles.game} ${game.world ? styles.gameWorld : styles.gamePlain} ${variant === 'deck' ? styles.deck : ''} ${selected ? styles.gameOn : ''}`}>
      <span className={styles.gameHead}>
        <span className={styles.gameName}>{game.name}</span>
        {game.tag ? <span className={styles.tag}>{game.tag}</span> : null}
        {shortcut ? <kbd className={styles.kbd} data-desk-only aria-hidden="true">{shortcut}</kbd> : null}
      </span>
      <span className={styles.gameText}>{game.description}</span>
      <span className={styles.voters}>{game.voters.map((v) => <Avatar key={v.id} nickname={v.nickname} kind={v.avatar} size="xs" />)}</span>
    </button>
  );
}
