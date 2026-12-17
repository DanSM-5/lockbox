import { test } from "node:test";
import assert from "node:assert/strict";
import { PREFERENCES, readPreference } from "../src/preferences.ts";
import { resolveTheme } from "../src/theme.ts";

test("stored preferences are used only when still allowed", () => {
  assert.equal(readPreference({}, PREFERENCES.theme), "system");
  assert.equal(readPreference({ theme: "dark" }, PREFERENCES.theme), "dark");
  assert.equal(readPreference({ theme: "purple" }, PREFERENCES.theme), "system", "unknown value → default");
  assert.equal(readPreference({ theme: 1 }, PREFERENCES.theme), "system", "wrong type → default");
  assert.equal(readPreference({ language: "es" }, PREFERENCES.language), "es");
  assert.equal(readPreference({ language: "fr" }, PREFERENCES.language), "system");
  assert.equal(readPreference({ compression: "xz" }, PREFERENCES.compression), "xz");
  assert.equal(readPreference({}, PREFERENCES.compression), "gzip", "D-004 default");
});

test("preference keys are unique", () => {
  const keys = Object.values(PREFERENCES).map((p) => p.key);
  assert.equal(new Set(keys).size, keys.length);
});

test("theme follows the setting, then the system, then light", () => {
  assert.equal(resolveTheme("dark", false), "dark");
  assert.equal(resolveTheme("light", true), "light");
  assert.equal(resolveTheme("system", true), "dark");
  assert.equal(resolveTheme("system", false), "light");
  assert.equal(resolveTheme("system", null), "light", "unknown system preference → light");
});
