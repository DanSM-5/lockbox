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
    invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
    Channel: new <T>() => TauriChannel<T>;
  };
  event: {
    listen<T>(event: string, handler: (e: TauriEvent<T>) => void): Promise<() => void>;
  };
}

declare global {
  interface Window {
    __TAURI__?: TauriGlobal;
  }
}

export function tauri(): TauriGlobal {
  const t = window.__TAURI__;
  if (!t) throw new Error("Lockbox has to run inside its desktop app.");
  return t;
}
