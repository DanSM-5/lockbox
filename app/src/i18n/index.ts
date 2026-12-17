// Internationalisation (D-020). Every string the UI shows comes from a dictionary here.
// English is the reference; other languages must define every English key (the compiler
// checks), so adding a language is: one dictionary + one entry in LANGUAGES + one manual.

import { en } from "./en.ts";
import type { MessageKey } from "./en.ts";
import { es } from "./es.ts";

export type { MessageKey };
export type Messages = Record<MessageKey, string>;

export interface Language {
  code: string;
  /** The language's own name, shown untranslated in the picker. */
  nativeName: string;
  messages: Messages;
}

export const LANGUAGES = [
  { code: "en", nativeName: "English", messages: en },
  { code: "es", nativeName: "Español", messages: es },
] as const satisfies readonly Language[];

export type LanguageCode = (typeof LANGUAGES)[number]["code"];
export const FALLBACK: LanguageCode = "en";

let current: LanguageCode = FALLBACK;
let messages: Messages = en;

export function isLanguageCode(v: unknown): v is LanguageCode {
  return LANGUAGES.some((l) => l.code === v);
}

/**
 * Picks the UI language: an explicit choice if supported, otherwise the first supported system
 * language ("es-MX" → "es"), otherwise English.
 */
export function resolveLanguage(preference: string, systemLanguages: readonly string[]): LanguageCode {
  if (isLanguageCode(preference)) return preference;
  for (const tag of systemLanguages) {
    const base = tag.toLowerCase().split(/[-_]/)[0];
    if (isLanguageCode(base)) return base;
  }
  return FALLBACK;
}

export function setLanguage(code: LanguageCode): void {
  current = code;
  messages = LANGUAGES.find((l) => l.code === code)!.messages;
}

export function language(): LanguageCode {
  return current;
}

/** Translates a key, filling `{name}` placeholders. Numbers are formatted for the language. */
export function t(key: MessageKey, params: Record<string, string | number> = {}): string {
  const template = messages[key] ?? en[key];
  return template.replace(/\{(\w+)\}/g, (whole, name: string) => {
    const v = params[name];
    if (v === undefined) return whole;
    return typeof v === "number" ? v.toLocaleString(current) : v;
  });
}

/** Keys that come in `.one` / `.other` pairs. */
export type PluralKey = {
  [K in MessageKey]: K extends `${infer Base}.one` ? Base : never;
}[MessageKey];

/** Plural-aware translation: uses `<key>.one` or `<key>.other`, with `{count}` filled in. */
export function tn(key: PluralKey, count: number, params: Record<string, string | number> = {}): string {
  const form = new Intl.PluralRules(current).select(count) === "one" ? "one" : "other";
  return t(`${key}.${form}` as MessageKey, { count, ...params });
}

/** Fills elements marked `data-i18n="key"` in static HTML. */
export function translateStatic(root: ParentNode): void {
  for (const el of root.querySelectorAll<HTMLElement>("[data-i18n]")) {
    el.textContent = t(el.dataset["i18n"] as MessageKey);
  }
  for (const el of root.querySelectorAll<HTMLElement>("[data-i18n-label]")) {
    el.setAttribute("aria-label", t(el.dataset["i18nLabel"] as MessageKey));
  }
}
