import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { LANGUAGES } from "../src/i18n/index.ts";
import { slug } from "../scripts/slug.mjs";

const docs = new URL("../../docs/", import.meta.url).pathname;
const manualFile = (code: string): string => (code === "en" ? "manual.md" : `manual.${code}.md`);

test("every UI language has a manual", () => {
  const files = readdirSync(docs, { withFileTypes: true }).map((e) => e.name);
  for (const { code } of LANGUAGES) assert.ok(files.includes(manualFile(code)), `docs/${manualFile(code)} is missing`);
});

test("links inside each manual point at a heading", () => {
  for (const { code } of LANGUAGES) {
    const text = readFileSync(docs + manualFile(code), "utf8");
    const ids = new Set([...text.matchAll(/^#{1,6} (.+)$/gm)].map((m) => slug(m[1]!)));
    const links = [...text.matchAll(/\]\(#([^)]+)\)/g)].map((m) => m[1]!);
    assert.ok(links.length > 5, `${code}: expected a table of contents`);
    for (const link of links) assert.ok(ids.has(link), `${code}: #${link} has no heading`);
  }
});
