// Checks the Play listing text against Play Console's length limits (docs/play/listing.md).
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const text = readFileSync(new URL("../docs/play/listing.md", import.meta.url), "utf8");
const LIMITS = { title: 30, short: 80, full: 4000 };

for (const lang of ["en", "es"]) {
  for (const [field, max] of Object.entries(LIMITS)) {
    test(`${field}:${lang} fits Play's ${max} characters`, () => {
      const m = text.match(new RegExp(`<!-- ${field}:${lang} -->\\n([\\s\\S]*?)\\n<!-- /${field}:${lang} -->`));
      assert.ok(m, `missing ${field}:${lang}`);
      const value = m[1].trim();
      assert.ok(value.length > 0, `${field}:${lang} is empty`);
      assert.ok([...value].length <= max, `${field}:${lang} has ${[...value].length} characters`);
    });
  }
}
