// User preferences (D-021). Each preference is declared once here: its storage key, allowed
// values and default. The backend stores them as key → JSON value without knowing what they
// are, so adding a preference needs no backend change.

import { api } from "./api.ts";
import { COMPRESSIONS } from "./compression.ts";
import type { Compression } from "./compression.ts";
import { LANGUAGES } from "./i18n/index.ts";
import type { LanguageCode } from "./i18n/index.ts";

export interface Preference<T extends string> {
  key: string;
  values: readonly T[];
  fallback: T;
}

function preference<T extends string>(key: string, values: readonly T[], fallback: T): Preference<T> {
  return { key, values, fallback };
}

export type LanguagePref = "system" | LanguageCode;
export type ThemePref = "system" | "light" | "dark";
export type NavPositionPref = "bottom" | "top";

export const PREFERENCES = {
  language: preference<LanguagePref>("language", ["system", ...LANGUAGES.map((l) => l.code)], "system"),
  theme: preference<ThemePref>("theme", ["system", "light", "dark"], "system"),
  compression: preference<Compression>("compression", COMPRESSIONS.map((c) => c.value), "gzip"),
  /** Where the tab bar sits on Android (D-028); not shown on desktop. */
  navPosition: preference<NavPositionPref>("navPosition", ["bottom", "top"], "bottom"),
};

/** A stored value if it's still allowed (settings may come from another version), else the default. */
export function readPreference<T extends string>(stored: Readonly<Record<string, unknown>>, p: Preference<T>): T {
  const v = stored[p.key];
  return typeof v === "string" && (p.values as readonly string[]).includes(v) ? (v as T) : p.fallback;
}

type Listener = (key: string) => void;

let stored: Record<string, unknown> = {};
const listeners = new Set<Listener>();

/** Loads the stored values (from app_info). */
export function loadPreferences(values: Record<string, unknown>): void {
  stored = { ...values };
}

export function getPreference<T extends string>(p: Preference<T>): T {
  return readPreference(stored, p);
}

/** Saves a preference and tells listeners. Throws if the value isn't allowed. */
export async function setPreference<T extends string>(p: Preference<T>, value: T): Promise<void> {
  if (!p.values.includes(value)) throw new Error(`"${value}" is not allowed for ${p.key}`); // i18n-ignore: a bug
  await api.setPreference(p.key, value);
  stored[p.key] = value;
  for (const l of listeners) l(p.key);
}

/** Calls `listener` with the key of every preference that changes. Returns an unsubscribe. */
export function onPreferenceChange(listener: Listener): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}
