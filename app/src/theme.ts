// Light/dark theme (D-021). "system" follows the OS and updates live; if the system
// preference can't be read, light is used.

import type { ThemePref } from "./preferences.ts";
import { tauriOrNull } from "./tauri.ts";

export type Theme = "light" | "dark";

export function resolveTheme(pref: ThemePref, systemPrefersDark: boolean | null): Theme {
  if (pref !== "system") return pref;
  return systemPrefersDark === true ? "dark" : "light";
}

const media = typeof matchMedia === "function" ? matchMedia("(prefers-color-scheme: dark)") : null;
let current: ThemePref = "system";

function paint(): void {
  document.documentElement.dataset["theme"] = resolveTheme(current, media ? media.matches : null);
}

/** Applies a theme preference to the page and to the native window frame. */
export function applyTheme(pref: ThemePref): void {
  current = pref;
  paint();
  // The title bar follows too; `null` hands it back to the system.
  void tauriOrNull()
    ?.window.getCurrentWindow()
    .setTheme(pref === "system" ? null : pref)
    .catch(() => undefined);
}

media?.addEventListener("change", () => {
  if (current === "system") paint();
});
