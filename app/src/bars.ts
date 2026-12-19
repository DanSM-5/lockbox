// Android system bar sizes (D-042). Some WebViews report env(safe-area-inset-*) as 0, so the app
// also gets the real sizes from Android (MainActivity.kt) and the CSS uses the larger of the two.

export interface Bars {
  top: number;
  right: number;
  bottom: number;
  left: number;
}

const SIDES = ["top", "right", "bottom", "left"] as const;

/** CSS variables for the bar sizes; anything that isn't a sane size counts as 0. */
export function barVariables(bars: Partial<Record<keyof Bars, unknown>>): Record<string, string> {
  const out: Record<string, string> = {};
  for (const side of SIDES) {
    const v = bars[side];
    const px = typeof v === "number" && Number.isFinite(v) && v >= 0 && v < 1000 ? v : 0;
    out[`--bar-${side}`] = `${px}px`;
  }
  return out;
}

function apply(bars: Partial<Bars>): void {
  for (const [name, value] of Object.entries(barVariables(bars))) document.documentElement.style.setProperty(name, value);
}

declare global {
  interface Window {
    LockboxBars?: { get(): string };
    lockboxSetBars?: (bars: Partial<Bars>) => void;
  }
}

/** Reads the sizes once and takes the updates Android pushes (rotation, folding, nav mode). */
export function watchSystemBars(): void {
  window.lockboxSetBars = apply;
  try {
    const now = window.LockboxBars?.get();
    if (now) apply(JSON.parse(now) as Partial<Bars>);
  } catch {
    // Keep the env() values alone.
  }
}
