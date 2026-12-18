import { test } from "node:test";
import assert from "node:assert/strict";
import { toGray } from "../src/scan.ts";
import { nextStep } from "../src/views/keys.ts";

const both = { canImport: true, canSave: true };

test("each kind of scanned QR code leads to its form", () => {
  assert.equal(nextStep({ kind: "publicKey", recipient: "age1x", keyKind: "classic", own: false }, both), "saveContact");
  assert.equal(nextStep({ kind: "publicKey", recipient: "age1x", keyKind: "classic", own: true }, both), "own");
  assert.equal(nextStep({ kind: "transfer" }, both), "importTransfer");
  assert.equal(nextStep({ kind: "secretKey" }, both), "importSecret");
  assert.equal(nextStep({ kind: "unknown" }, both), "unknown");
});

test("a scan needing a form that isn't shown is not offered", () => {
  assert.equal(nextStep({ kind: "transfer" }, { canImport: false, canSave: true }), "unknown");
  assert.equal(nextStep({ kind: "publicKey", recipient: "age1x", keyKind: "classic", own: false }, { canImport: true, canSave: false }), "unknown");
});

test("pixels become gray with the usual weights", () => {
  const rgba = new Uint8Array([255, 255, 255, 255, 0, 0, 0, 255, 255, 0, 0, 255, 0, 255, 0, 0]);
  assert.deepEqual([...toGray(rgba)], [255, 0, 76, 150]);
});
