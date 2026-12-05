import { forwardRef } from 'react';
import { Screen } from '../../primitives/Screen';
import { Button, Strip, TopBar } from '../../primitives/Controls';
import { Countdown } from '../../primitives/Countdown';
import { Scoreboard } from '../../platform/Scoreboard';
import { InviteTile } from '../../platform/Invite';
import { onOtherButton, useKeys } from '../../primitives/useKeys';
import { AnswerCard, AnswerHand, JudgeBadge, PlayedStrip, PromptCard, RevealProgress, WinnerBanner, type HandCard } from './Cards';
import { CardBag, type CardBagHandle } from './CardBag';
import { ReactionLayer, ReactionTray } from './Reactions';
import type { PlayerView, Reaction, ReactionKind, ScoreRow } from '../../types';
import styles from './badTakes.module.css';

const WORLD = 'bad-takes' as const;

/** The Invite tile for the top bar's extra slot, when the screen has one. From kit update 2. */
const invite = (onInvite?: () => void) => (onInvite ? <InviteTile onClick={onInvite} /> : undefined);

export interface BadTakesPlayScreenProps {
  judge: PlayerView;
  seconds: number;
  prompt: string;
  blanks: 1 | 2;
  hand: HandCard[];
  /** Picked card ids, in order. */
  picked: string[];
  others: (PlayerView & { played: boolean })[];
  onPick: (id: string) => void;
  /** Added in rustyparty: shows a button that plays the picked cards, so a tap only picks. */
  onPlay?: () => void;
  /** The cards have been sent, so the button can't send them twice. */
  sent?: boolean;
  /** Added in rustyparty: shows the Invite tile in the top bar. */
  onInvite?: () => void;
}
export function BadTakesPlayScreen({ judge, seconds, prompt, blanks, hand, picked, others, onPick, onPlay, sent, onInvite }: BadTakesPlayScreenProps) {
  const answers = picked.map((id) => hand.find((c) => c.id === id)?.text);
  const ready = picked.length === blanks;
  // From kit update 2: after one of two picks, it asks for one more
  const playLabel = blanks === 2 ? (ready ? 'Play these cards' : picked.length ? 'Tap one more card' : 'Tap two cards') : (ready ? 'Play this card' : 'Tap a card');
  // From kit update 2: number keys pick, Enter plays. Changed in rustyparty: Enter doesn't also click a focused card, can't play
  // twice, leaves other focused buttons to their own click, and a held key doesn't repeat
  useKeys((e) => {
    if (e.repeat || onOtherButton(e)) return;
    const n = Number(e.key);
    if (n >= 1 && n <= hand.length) onPick(hand[n - 1].id);
    if (e.key === 'Enter') { e.preventDefault(); if (ready && !sent) onPlay?.(); }
  });
  return (
    <Screen world={WORLD}
      glance={<><TopBar extra={invite(onInvite)} timer={<Countdown seconds={seconds} />}><JudgeBadge judge={judge} /></TopBar><PromptCard text={prompt} answers={answers} numbered={blanks === 2} /></>}
      thumb={<>{blanks === 2 ? <Strip>Pick two cards, in order</Strip> : <PlayedStrip players={others} />}<AnswerHand cards={hand} picked={picked} numbered={blanks === 2} onPick={onPick} />
        {onPlay ? <Button disabled={!ready || sent} onClick={onPlay}>{playLabel}</Button> : null}</>} />
  );
}

export interface BadTakesWaitScreenProps {
  judge: PlayerView;
  isJudge: boolean;
  seconds: number;
  prompt: string;
  others: (PlayerView & { played: boolean })[];
  /** Your answers, for people who have played. */
  mine?: string[];
  /** Everyone has played. The judge sees the pull button. */
  allIn?: boolean;
  onPull?: () => void;
  /** Added in rustyparty: shows the Invite tile in the top bar. */
  onInvite?: () => void;
}
/** While people play. Pass a ref and call dropIn each time someone plays. */
export const BadTakesWaitScreen = forwardRef<CardBagHandle, BadTakesWaitScreenProps>(function BadTakesWaitScreen({ judge, isJudge, seconds, prompt, others, mine, allIn, onPull, onInvite }, ref) {
  // From kit update 2: the judge pulls the first card with Space or Enter. Changed in rustyparty: not from a held key or another focused button
  useKeys((e) => { if (e.repeat || onOtherButton(e)) return; if ((e.key === 'Enter' || e.key === ' ') && isJudge && allIn) { e.preventDefault(); onPull?.(); } });
  return (
    <Screen world={WORLD}
      glance={<><TopBar extra={invite(onInvite)} timer={allIn ? undefined : <Countdown seconds={seconds} />}><JudgeBadge judge={judge} isMe={isJudge} /></TopBar><PromptCard text={prompt} /></>}
      thumb={<><PlayedStrip players={others} />{mine && !isJudge ? <Strip>You played: {mine.join(' / ')}</Strip> : null}<CardBag ref={ref} />
        {isJudge ? (allIn ? <Button onClick={onPull}>Pull the first card</Button> : <Strip center>Wait for the answers</Strip>) : (allIn ? <Strip center>{judge.nickname} pulls the cards out next</Strip> : null)}</>} />
  );
});

export interface BadTakesRevealScreenProps {
  judge: PlayerView;
  isJudge: boolean;
  prompt: string;
  /** Answers shown so far in the blank. Empty while the card is on its way. */
  answers: string[];
  shown: number;
  total: number;
  numbered?: boolean;
  onNext?: () => void;
  /** Added in rustyparty: shows the Invite tile in the top bar. */
  onInvite?: () => void;
  /** From kit update 2: everyone but the judge gets the reaction tray, and reactions float over the screen. */
  onReact?: (kind: ReactionKind) => void;
  reactions?: Reaction[];
}
/** Cards come out one at a time. Pass a ref and call pullOut with the card's text. */
export const BadTakesRevealScreen = forwardRef<CardBagHandle, BadTakesRevealScreenProps>(function BadTakesRevealScreen({ judge, isJudge, prompt, answers, shown, total, numbered, onNext, onInvite, onReact, reactions = [] }, ref) {
  const last = shown >= total;
  // From kit update 2: the judge pulls the next card with Space or Enter. Changed in rustyparty: not from a held key or another focused button
  useKeys((e) => { if (e.repeat || onOtherButton(e)) return; if ((e.key === 'Enter' || e.key === ' ') && isJudge) { e.preventDefault(); onNext?.(); } });
  return (
    <Screen world={WORLD}
      glance={<><TopBar extra={invite(onInvite)}><JudgeBadge judge={judge} isMe={isJudge} /></TopBar><PromptCard text={prompt} answers={answers} numbered={numbered} /></>}
      thumb={<><RevealProgress total={total} shown={shown} note={isJudge || !onReact ? undefined : `${judge.nickname} is reading`} /><CardBag ref={ref} />
        {isJudge ? <Button onClick={onNext}>{last ? `Show all ${total} cards` : 'Pull the next card'}</Button> : onReact ? <ReactionTray onReact={onReact} /> : <Strip center>{judge.nickname} is reading it out</Strip>}</>}>
      <ReactionLayer reactions={reactions} />
    </Screen>
  );
});

export interface PlayedAnswer { id: string; texts: string[]; }
export interface BadTakesJudgingScreenProps {
  judge: PlayerView;
  isJudge: boolean;
  seconds: number;
  prompt: string;
  answers: PlayedAnswer[];
  /** The judge's current choice. Other players never see it. */
  selectedId?: string;
  onSelect?: (id: string) => void;
  onConfirm?: () => void;
  /** Added in rustyparty: shows the Invite tile in the top bar. */
  onInvite?: () => void;
  /** From kit update 2: everyone but the judge gets the reaction tray, and reactions float over the screen. */
  onReact?: (kind: ReactionKind) => void;
  reactions?: Reaction[];
}
/** All cards, no names. The judge taps one, then gives it the point. */
export function BadTakesJudgingScreen({ judge, isJudge, seconds, prompt, answers, selectedId, onSelect, onConfirm, onInvite, onReact, reactions = [] }: BadTakesJudgingScreenProps) {
  const chosen = isJudge ? answers.find((a) => a.id === selectedId) : undefined;
  // From kit update 2: number keys choose, Enter gives the point. Changed in rustyparty: Enter doesn't also click a focused card
  useKeys((e) => {
    if (!isJudge || e.repeat || onOtherButton(e)) return;
    const n = Number(e.key);
    if (n >= 1 && n <= answers.length) onSelect?.(answers[n - 1].id);
    if (e.key === 'Enter') { e.preventDefault(); if (selectedId) onConfirm?.(); }
  });
  return (
    <Screen world={WORLD}
      glance={<><TopBar extra={invite(onInvite)} timer={<Countdown seconds={seconds} />}><JudgeBadge judge={judge} isMe={isJudge} /></TopBar><PromptCard text={prompt} answers={chosen?.texts} /></>}
      thumb={<><div className={styles.choose}>{answers.map((a, i) => <AnswerCard key={a.id} text={a.texts.join(' / ')} selected={isJudge && a.id === selectedId} shortcut={isJudge && i < 9 ? i + 1 : undefined} onSelect={isJudge ? () => onSelect?.(a.id) : undefined} />)}</div>
        {isJudge ? <Button disabled={!selectedId} onClick={onConfirm}>{selectedId ? 'Give it the point' : 'Tap the best card'}</Button> : onReact ? <ReactionTray onReact={onReact} /> : <Strip center>{judge.nickname} is choosing</Strip>}</>}>
      <ReactionLayer reactions={reactions} />
    </Screen>
  );
}

export interface BadTakesWinnerScreenProps {
  winner: PlayerView;
  prompt: string;
  answers: string[];
  rows: ScoreRow[];
  /** "Time's up! Random pick" when the judge ran out of time. */
  note?: string;
}
/** Four seconds: the winning sentence, who played it, and the score going up. */
export function BadTakesWinnerScreen({ winner, prompt, answers, rows, note }: BadTakesWinnerScreenProps) {
  return (
    <Screen world={WORLD}
      glance={<><WinnerBanner player={winner} note={note} /><PromptCard text={prompt} answers={answers} size="big" /></>}
      thumb={<Scoreboard rows={rows} />} />
  );
}
