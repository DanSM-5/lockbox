import { test } from "node:test";
import assert from "node:assert/strict";
import { en } from "../src/i18n/en.ts";
import type { MessageKey } from "../src/i18n/en.ts";
import { LANGUAGES, language, resolveLanguage, setLanguage, t, tn } from "../src/i18n/index.ts";

const placeholders = (s: string): string[] => [...s.matchAll(/\{(\w+)\}/g)].map((m) => m[1]!).sort();

test("language follows the preference, then the system, then English", () => {
  assert.equal(resolveLanguage("es", ["en-US"]), "es");
  assert.equal(resolveLanguage("system", ["es-MX", "en-US"]), "es");
  assert.equal(resolveLanguage("system", ["es_AR"]), "es");
  assert.equal(resolveLanguage("system", ["fr-FR", "es-ES"]), "es", "first supported system language");
  assert.equal(resolveLanguage("system", ["fr-FR", "de"]), "en", "unsupported → English");
  assert.equal(resolveLanguage("system", []), "en");
  assert.equal(resolveLanguage("klingon", ["EN-gb"]), "en", "unknown preference → system");
});

test("every language has every message, with the same placeholders", () => {
  const keys = Object.keys(en) as MessageKey[];
  for (const lang of LANGUAGES) {
    assert.deepEqual(Object.keys(lang.messages).sort(), [...keys].sort(), `${lang.code}: keys differ from English`);
    for (const key of keys) {
      const text = lang.messages[key];
      assert.ok(text.trim().length > 0, `${lang.code}: ${key} is empty`);
      assert.deepEqual(placeholders(text), placeholders(en[key]), `${lang.code}: ${key} placeholders differ`);
    }
  }
});

test("plural keys come in pairs", () => {
  const keys = Object.keys(en);
  for (const k of keys.filter((k) => k.endsWith(".one"))) assert.ok(keys.includes(k.replace(/\.one$/, ".other")), k);
  for (const k of keys.filter((k) => k.endsWith(".other"))) assert.ok(keys.includes(k.replace(/\.other$/, ".one")), k);
});

test("t fills placeholders and formats numbers for the language", () => {
  setLanguage("en");
  assert.equal(t("lock.in", { dir: "/home/mom" }), "in /home/mom");
  assert.equal(tn("files", 1), "1 file");
  assert.equal(tn("files", 1200), "1,200 files");
  assert.equal(tn("files", 0), "0 files");
  setLanguage("es");
  assert.equal(language(), "es");
  assert.equal(tn("files", 1), "1 archivo");
  assert.equal(tn("files", 2), "2 archivos");
  assert.equal(t("settings.version", { version: "0.2.0" }), "Versión 0.2.0");
  setLanguage("en");
});

test("missing parameters are left visible rather than dropped", () => {
  setLanguage("en");
  assert.equal(t("lock.in"), "in {dir}");
});
