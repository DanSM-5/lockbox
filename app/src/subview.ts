// Sub-screens that replace a screen's content without changing the route (e.g. "See what's
// inside"). Opening one adds a history entry, so the phone's Back button and the in-app Back
// button do the same thing: close the sub-screen and return to the screen under it.

let onBack: (() => void) | null = null;
let openedAt = "";

/** Call when a sub-screen is shown; `back` restores the screen under it. */
export function openSubview(back: () => void): void {
  onBack = back;
  openedAt = location.hash;
  history.pushState({ subview: true }, "");
}

/** The in-app Back button: goes back through history, which runs the sub-screen's `back`. */
export function closeSubview(): void {
  if (onBack) history.back();
}

/** Forgets an open sub-screen (called when the route changes). */
export function resetSubview(): void {
  onBack = null;
}

// (Guarded so the module can be imported by tests that run outside a browser.)
if (typeof window !== "undefined") window.addEventListener("popstate", () => {
  // Only a Back press on the same route closes the sub-screen; route changes are handled by main.ts.
  if (!onBack || location.hash !== openedAt) return;
  const back = onBack;
  onBack = null;
  back();
});
