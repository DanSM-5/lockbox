import type { AppInfo } from "../api.ts";

export type Route = "home" | "lock" | "unlock" | "keys" | "backup" | "help";

/** What every screen gets: current app info and navigation. */
export interface Ctx {
  info: AppInfo;
  /** Reloads app info (after keys or settings change). */
  refresh(): Promise<void>;
  go(route: Route): void;
}
