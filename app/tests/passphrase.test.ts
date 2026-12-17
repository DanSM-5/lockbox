import { test } from "node:test";
import assert from "node:assert/strict";
import { checkNewPassphrase, MIN_LENGTH } from "../src/passphrase.ts";

test("passphrase rules", () => {
  assert.match(checkNewPassphrase("", "")!, /Type a passphrase/);
  assert.match(checkNewPassphrase("short", "short")!, new RegExp(`${MIN_LENGTH} characters`));
  assert.match(checkNewPassphrase("a long enough one", "a long enough onE")!, /don't match/);
  assert.equal(checkNewPassphrase("a long enough one", "a long enough one"), null);
  // Counted in characters, not UTF-16 units.
  assert.notEqual(checkNewPassphrase("🎄🎄🎄🎄🎄", "🎄🎄🎄🎄🎄"), null);
});
