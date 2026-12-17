import { test } from "node:test";
import assert from "node:assert/strict";
import { COMPRESSIONS, isCompression, withCompression } from "../src/compression.ts";
import { en } from "../src/i18n/en.ts";

test("file names follow the compression", () => {
  assert.equal(withCompression("Photos.tar.gz.age", "xz"), "Photos.tar.xz.age");
  assert.equal(withCompression("Photos.tar.xz.age", "none"), "Photos.tar.age");
  assert.equal(withCompression("Photos.tar.age", "zstd"), "Photos.tar.zst.age");
  assert.equal(withCompression("my.notes.tar.bz2.age", "gzip"), "my.notes.tar.gz.age");
});

test("choices match D-004: no zip, 7z or lzma", () => {
  assert.deepEqual(COMPRESSIONS.map((c) => c.value).sort(), ["bzip2", "gzip", "none", "xz", "zstd"]);
  assert.ok(isCompression("gzip"));
  assert.ok(!isCompression("zip"));
  assert.equal(COMPRESSIONS.filter((c) => !c.advanced).length, 4);
});

test("every choice has a label and a hint", () => {
  for (const c of COMPRESSIONS) {
    assert.ok(`compression.${c.value}` in en, c.value);
    assert.ok(`compression.${c.value}.hint` in en, c.value);
  }
});
