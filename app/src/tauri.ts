// Typed access to Tauri's global API (enabled by `withGlobalTauri`), so no npm package ships
// with the app (D-008, D-010).

export interface TauriChannel<T> {
  onmessage: (message: T) => void;
}

export interface TauriEvent<T> {
  payload: T;
}

interface TauriGlobal {
  core: {
    invoke<T>(
      command: string,
      args?: Record<string, unknown> | Uint8Array,
      options?: { headers: Record<string, string> },
    ): Promise<T>;
    Channel: new <T>() => TauriChannel<T>;
  };
  event: {
    listen<T>(event: string, handler: (e: TauriEvent<T>) => void): Promise<() => void>;
  };
  window: {
    getCurrentWindow(): { setTheme(theme: "light" | "dark" | null): Promise<void> };
  };
}

declare global {
  interface Window {
    __TAURI__?: TauriGlobal;
  }
}

/** Tauri's API; throws `NotInApp` when the page is opened outside the desktop app. */
export function tauri(): TauriGlobal {
  const t = window.__TAURI__;
  if (!t) throw new NotInApp();
  return t;
}

export function tauriOrNull(): TauriGlobal | null {
  return window.__TAURI__ ?? null;
}

export class NotInApp extends Error {
  constructor() {
    super("not running inside the desktop app"); // i18n-ignore: shown via error.notInApp
  }
}
