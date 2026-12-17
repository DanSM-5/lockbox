import { test } from "node:test";
import assert from "node:assert/strict";
import { baseName, formatBytes, formatFiles, joinPath, percent } from "../src/format.ts";
import { setLanguage } from "../src/i18n/index.ts";

test("formatBytes uses friendly units", () => {
  setLanguage("en");
  assert.equal(formatBytes(0), "0 bytes");
  assert.equal(formatBytes(1), "1 byte");
  assert.equal(formatBytes(1023), "1,023 bytes");
  assert.equal(formatBytes(1536), "1.5 KB");
  assert.equal(formatBytes(5 * 1024 ** 3), "5.0 GB");
  assert.equal(formatBytes(150 * 1024 ** 2), "150 MB");
  assert.equal(formatBytes(-1), "?");
});

test("formatBytes and formatFiles follow the language", () => {
  setLanguage("es");
  assert.equal(formatBytes(1536), "1,5 KB");
  assert.equal(formatBytes(1), "1 byte");
  assert.equal(formatFiles(3), "3 archivos");
  setLanguage("en");
  assert.equal(formatFiles(1), "1 file");
});

test("percent is clamped and safe with zero totals", () => {
  assert.equal(percent(0, 0), 0);
  assert.equal(percent(50, 200), 25);
  assert.equal(percent(300, 200), 100);
  assert.equal(percent(199, 200), 99);
});

test("paths on both platforms", () => {
  assert.equal(baseName("/home/mom/Photos/"), "Photos");
  assert.equal(baseName("C:\\Users\\Mom\\tax.pdf"), "tax.pdf");
  assert.equal(joinPath("/home/mom", "a.age"), "/home/mom/a.age");
  assert.equal(joinPath("C:\\Users\\Mom", "a.age"), "C:\\Users\\Mom\\a.age");
  assert.equal(joinPath("C:\\", "a.age"), "C:\\a.age");
});
