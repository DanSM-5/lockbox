import { test } from "node:test";
import assert from "node:assert/strict";
import { friendlyError, isUiError } from "../src/errors.ts";

test("known codes get plain sentences", () => {
  assert.match(friendlyError({ code: "wrongPassphrase", message: "wrong passphrase" }).title, /Caps Lock/);
  assert.match(friendlyError({ code: "corrupt", message: "x" }).title, /Nothing was unlocked/);
  assert.equal(friendlyError({ code: "corrupt", message: "x" }).detail, undefined);
});

test("io errors keep the technical detail", () => {
  const f = friendlyError({ code: "io", message: "/x: permission denied" });
  assert.match(f.title, /couldn't read or write/);
  assert.equal(f.detail, "/x: permission denied");
});

test("unknown codes fall back to the message, tidied", () => {
  assert.equal(friendlyError({ code: "invalidInput", message: "give the key a name" }).title, "Give the key a name.");
  assert.equal(friendlyError(new Error("boom")).detail, "boom");
  assert.ok(!isUiError("nope"));
});
