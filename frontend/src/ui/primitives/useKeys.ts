import { useEffect, useLayoutEffect, useRef } from 'react';

// Changed in rustyparty: how many overlays like the invite card are open. While one is, keys only reach it
let modalsOpen = 0;

/**
 * From kit update 2: calls the handler for key presses anywhere on the page, except while typing in a field.
 * Changed in rustyparty: an overlay passes layer 'modal', and while one is open the screens behind it hear no keys.
 */
export function useKeys(handler: (e: KeyboardEvent) => void, enabled = true, layer: 'screen' | 'modal' = 'screen') {
  const ref = useRef(handler);
  // Keep the latest handler without touching the ref during render
  useLayoutEffect(() => { ref.current = handler; });
  useEffect(() => {
    if (!enabled) return;
    if (layer === 'modal') modalsOpen += 1;
    const onKey = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement | null;
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.isContentEditable)) return;
      if (layer === 'screen' && modalsOpen > 0) return;
      ref.current(e);
    };
    window.addEventListener('keydown', onKey);
    return () => {
      window.removeEventListener('keydown', onKey);
      if (layer === 'modal') modalsOpen -= 1;
    };
  }, [enabled, layer]);
}

/** Changed in rustyparty: Enter or Space on a focused button other than a pickable card is that button's own click, so a screen's shortcut leaves it alone. */
export function onOtherButton(e: KeyboardEvent): boolean {
  const t = e.target;
  return (e.key === 'Enter' || e.key === ' ') && t instanceof HTMLButtonElement && !t.hasAttribute('aria-pressed');
}