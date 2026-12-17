import { test } from "node:test";
import assert from "node:assert/strict";
import { friendlyError, isUiError } from "../src/errors.ts";
import { setLanguage } from "../src/i18n/index.ts";
import { NotInApp } from "../src/tauri.ts";

test("known codes get plain sentences", () => {
  setLanguage("en");
  assert.match(friendlyError({ code: "wrongPassphrase", message: "wrong passphrase" }).title, /Caps Lock/);
  assert.match(friendlyError({ code: "corrupt", message: "x" }).title, /Nothing was unlocked/);
  assert.equal(friendlyError({ code: "corrupt", message: "x" }).detail, undefined);
  assert.match(friendlyError({ code: "mixedKeyKinds", message: "x" }).title, /can't be used together/);
});

test("every backend code has a sentence in every language", () => {
  const codes = ["wrongPassphrase", "wrongKey", "notEncrypted", "corrupt", "outputExists", "cancelled", "noKey", "busy",
    "invalidKey", "sshOwnKey", "mixedKeyKinds", "duplicate", "missingLabel", "io"];
  for (const lang of ["en", "es"] as const) {
    setLanguage(lang);
    for (const code of codes) {
      const title = friendlyError({ code, message: "technical" }).title;
      assert.ok(!title.includes("error."), `${lang}: ${code} has no message`);
      assert.notEqual(title, friendlyError({ code: "unknown", message: "" }).title, `${lang}: ${code} falls back`);
    }
  }
  setLanguage("en");
});

test("io errors keep the technical detail", () => {
  setLanguage("en");
  const f = friendlyError({ code: "io", message: "/x: permission denied" });
  assert.match(f.title, /couldn't read or write/);
  assert.equal(f.detail, "/x: permission denied");
});

test("unknown codes and exceptions show a generic sentence with the detail", () => {
  setLanguage("es");
  assert.deepEqual(friendlyError({ code: "invalidInput", message: "nothing selected" }), { title: "Algo salió mal.", detail: "nothing selected" });
  assert.equal(friendlyError(new Error("boom")).detail, "boom");
  assert.match(friendlyError(new NotInApp()).title, /aplicación de escritorio/);
  assert.ok(!isUiError("nope"));
  setLanguage("en");
});
