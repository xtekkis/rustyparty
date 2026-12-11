export type IconName = 'back' | 'copy' | 'share' | 'delete' | 'scan' | 'tick' | 'close' | 'expand' | 'settings';
const PATHS: Record<IconName, { box: string; d: string }> = {
  back: { box: '0 0 24 24', d: 'M10 5l-7 7 7 7M3 12h18' },
  copy: { box: '0 0 24 24', d: 'M9 9h11v11H9zM5 15H4V4h11v1' },
  share: { box: '0 0 24 24', d: 'M12 15V3M7 8l5-5 5 5M5 13v8h14v-8' },
  delete: { box: '0 0 28 24', d: 'M9 3h17v18H9l-7-9zM13 8l8 8M21 8l-8 8' },
  scan: { box: '0 0 24 24', d: 'M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5M9 9h6v6H9z' },
  tick: { box: '0 0 20 20', d: 'M4 11l4 4 8-10' },
  // From kit update 2
  close: { box: '0 0 24 24', d: 'M5 5l14 14M19 5L5 19' },
  expand: { box: '0 0 24 24', d: 'M14 4h6v6M10 20H4v-6M20 4l-7 7M4 20l7-7' },
  // Added in rustyparty: a gear for the host's game settings, drawn like the others
  settings: { box: '0 0 24 24', d: 'M10.3 5L10.5 2.3L13.5 2.3L13.7 5L15.7 5.8L17.8 4.1L19.9 6.2L18.2 8.3L19 10.3L21.7 10.5L21.7 13.5L19 13.7L18.2 15.7L19.9 17.8L17.8 19.9L15.7 18.2L13.7 19L13.5 21.7L10.5 21.7L10.3 19L8.3 18.2L6.2 19.9L4.1 17.8L5.8 15.7L5 13.7L2.3 13.5L2.3 10.5L5 10.3L5.8 8.3L4.1 6.2L6.2 4.1L8.3 5.8zM15 12a3 3 0 1 1-6 0a3 3 0 1 1 6 0z' },
};
/** Square-ended line icons. They take the text colour of their parent. */
export function Icon({ name, className }: { name: IconName; className?: string }) {
  const { box, d } = PATHS[name];
  return (
    <svg viewBox={box} width="24" height="24" fill="none" stroke="currentColor" strokeWidth={name === 'tick' ? 3 : 2} strokeLinecap="square" aria-hidden="true" className={className}>
      <path d={d} />
    </svg>
  );
}
