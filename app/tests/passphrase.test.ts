import { test } from "node:test";
import assert from "node:assert/strict";
import { setLanguage } from "../src/i18n/index.ts";
import { checkNewPassphrase, MIN_LENGTH } from "../src/passphrase.ts";

test("passphrase rules", () => {
  setLanguage("en");
  assert.match(checkNewPassphrase("", "")!, /Type a passphrase/);
  assert.match(checkNewPassphrase("short", "short")!, new RegExp(`${MIN_LENGTH} characters`));
  assert.match(checkNewPassphrase("a long enough one", "a long enough onE")!, /don't match/);
  assert.equal(checkNewPassphrase("a long enough one", "a long enough one"), null);
  // Counted in characters, not UTF-16 units.
  assert.notEqual(checkNewPassphrase("🎄🎄🎄🎄🎄", "🎄🎄🎄🎄🎄"), null);
});

test("passphrase messages are translated", () => {
  setLanguage("es");
  assert.match(checkNewPassphrase("short", "short")!, new RegExp(`al menos ${MIN_LENGTH} caracteres`));
  setLanguage("en");
});
