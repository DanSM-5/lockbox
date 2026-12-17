import { test } from "node:test";
import assert from "node:assert/strict";
import { setLanguage } from "../src/i18n/index.ts";
import { backupSheet } from "../src/views/backup.ts";
import { describeWarning } from "../src/views/unlock.ts";

const KEY = "AGE-SECRET-KEY-PQ-1EXAMPLE";

test("the backup page has the key and the recovery commands in every language", () => {
  for (const lang of ["en", "es"] as const) {
    setLanguage(lang);
    const sheet = backupSheet(KEY);
    assert.ok(sheet.includes(`\n${KEY}\n`), lang);
    assert.ok(sheet.includes("age -d -i key.txt NAME.tar.gz.age | tar -xzf -"), lang);
    assert.ok(sheet.includes("age-keygen -y key.txt"), lang);
    assert.ok(!sheet.includes("{"), `${lang}: unfilled placeholder`);
  }
  setLanguage("es");
  assert.match(backupSheet(KEY), /Claves > Ya tengo una clave/, "names the Spanish buttons");
  setLanguage("en");
  assert.match(backupSheet(KEY), /Keys > I already have a key/);
});

test("unlock warnings are described in the UI language", () => {
  setLanguage("en");
  assert.equal(
    describeWarning({ kind: "renamed", path: "a/CON", to: "a/_CON" }),
    "Renamed a/CON to a/_CON: the name isn't allowed on this computer.",
  );
  setLanguage("es");
  assert.match(describeWarning({ kind: "unsafePath", path: "../x", to: null }), /^Se omitió \.\.\/x/);
  setLanguage("en");
});
