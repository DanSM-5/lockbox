// Entry point: routing between screens, drag and drop, and files opened with the app.

import { api } from "./api.ts";
import { watchSystemBars } from "./bars.ts";
import type { AppInfo } from "./api.ts";
import { errorNotice } from "./dom.ts";
import { resolveLanguage, setLanguage, translateStatic } from "./i18n/index.ts";
import { getPreference, loadPreferences, onPreferenceChange, PREFERENCES } from "./preferences.ts";
import { tauri } from "./tauri.ts";
import { resetSubview } from "./subview.ts";
import { applyTheme } from "./theme.ts";
import { renderBackup } from "./views/backup.ts";
import type { Ctx, Route } from "./views/context.ts";
import { renderHelp } from "./views/help.ts";
import { renderHome } from "./views/home.ts";
import { renderKeys } from "./views/keys.ts";
import { addToLock, renderLock } from "./views/lock.ts";
import { renderSettings } from "./views/settings.ts";
import { forgetUnlockSecret, openForUnlock, renderUnlock } from "./views/unlock.ts";

const ROUTES: readonly Route[] = ["home", "lock", "unlock", "keys", "backup", "settings", "help"];
const main = document.getElementById("app")!;

let info: AppInfo;

const ctx: Ctx = {
  get info() {
    return info;
  },
  async refresh() {
    info = await api.appInfo();
  },
  go(route) {
    if (location.hash === `#${route}`) render();
    else location.hash = route;
  },
};

function currentRoute(): Route {
  const r = location.hash.slice(1);
  return (ROUTES as readonly string[]).includes(r) ? (r as Route) : "home";
}

function render(): void {
  const route = currentRoute();
  resetSubview();
  if (route !== "unlock") forgetUnlockSecret();
  main.replaceChildren();
  for (const a of document.querySelectorAll<HTMLAnchorElement>("nav a")) {
    a.toggleAttribute("aria-current", a.getAttribute("href") === `#${route}`);
  }
  try {
    switch (route) {
      case "home": renderHome(main, ctx); break;
      case "lock": renderLock(main, ctx); break;
      case "unlock": renderUnlock(main, ctx); break;
      case "keys": renderKeys(main, ctx); break;
      case "backup": renderBackup(main, ctx); break;
      case "settings": renderSettings(main, ctx); break;
      case "help": void renderHelp(main); break;
    }
  } catch (e) {
    main.append(errorNotice(e));
  }
  main.focus({ preventScroll: true });
  window.scrollTo(0, 0);
}

/** Dropped (or double-clicked) paths: one .age file → Unlock; anything else → Lock. */
async function handlePaths(paths: string[]): Promise<void> {
  if (paths.length === 0) return;
  if (paths.length === 1 && paths[0]!.toLowerCase().endsWith(".age")) {
    ctx.go("unlock");
    await openForUnlock(paths[0]!);
  } else {
    ctx.go("lock");
    await addToLock(paths);
  }
}

/** Picks the UI language from the preference and the system, and translates the page frame. */
function applyLanguage(): void {
  const code = resolveLanguage(getPreference(PREFERENCES.language), navigator.languages);
  setLanguage(code);
  document.documentElement.lang = code;
  translateStatic(document);
}

async function start(): Promise<void> {
  // System language and theme first, so even a startup error is shown in them.
  applyLanguage();
  applyTheme("system");
  try {
    await ctx.refresh();
  } catch (e) {
    main.replaceChildren(errorNotice(e));
    return;
  }
  loadPreferences(info.preferences);
  // Android gets the tab bar layout (D-028); CSS and the theme key off these attributes.
  document.documentElement.dataset.platform = info.platform;
  document.documentElement.dataset.nav = getPreference(PREFERENCES.navPosition);
  if (info.platform === "android") watchSystemBars();
  applyLanguage();
  applyTheme(getPreference(PREFERENCES.theme));
  onPreferenceChange((key) => {
    if (key === PREFERENCES.language.key) {
      applyLanguage();
      render();
    } else if (key === PREFERENCES.theme.key) {
      applyTheme(getPreference(PREFERENCES.theme));
    } else if (key === PREFERENCES.navPosition.key) {
      document.documentElement.dataset.nav = getPreference(PREFERENCES.navPosition);
    }
  });
  window.addEventListener("hashchange", render);
  render();

  const hint = document.getElementById("drop-hint")!;
  const events = tauri().event;
  await events.listen("tauri://drag-enter", () => (hint.hidden = false));
  await events.listen("tauri://drag-leave", () => (hint.hidden = true));
  await events.listen<{ paths: string[] }>("tauri://drag-drop", (e) => {
    hint.hidden = true;
    void handlePaths(e.payload.paths).catch((err) => main.prepend(errorNotice(err)));
  });
  try {
    await handlePaths(await api.startupFiles());
  } catch (err) {
    main.prepend(errorNotice(err));
  }
  // Android: files shared with Lockbox while it was in the background arrive when it comes back.
  if (info.platform === "android") {
    document.addEventListener("visibilitychange", () => {
      if (document.visibilityState !== "visible") return;
      void api.startupFiles().then(handlePaths).catch((err) => main.prepend(errorNotice(err)));
    });
  }
}

document.addEventListener("DOMContentLoaded", () => void start());
