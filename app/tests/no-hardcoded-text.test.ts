// D-020: text the UI shows must come from the dictionaries. This flags string literals in the
// UI code that look like English words. Untranslatable names go in ALLOWED; a developer-only
// message (never shown as is) is marked with an `i18n-ignore` comment on its line.
import { test } from "node:test";
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";

const ALLOWED = new Set(["Lockbox", "Enter"]);

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((e) => {
    const path = `${dir}/${e.name}`;
    if (e.isDirectory()) return e.name === "i18n" ? [] : sources(path);
    return e.name.endsWith(".ts") ? [path] : [];
  });
}

test("UI code has no hard-coded text", () => {
  const problems: string[] = [];
  for (const file of sources(new URL("../src", import.meta.url).pathname)) {
    const code = readFileSync(file, "utf8")
      .split("\n")
      .filter((line) => !line.includes("i18n-ignore"))
      .join("\n")
      .replace(/\/\*[\s\S]*?\*\//g, "")
      .replace(/^\s*\/\/.*$/gm, "")
      .replace(/\s\/\/ .*$/gm, "");
    for (const m of code.matchAll(/(["`])((?:(?!\1)[^\\\n]|\\.)*)\1/g)) {
      const text = m[2]!;
      const looksLikeText = /^[A-Z][a-z]+(\W|$)/.test(text) || /[a-z]{2,} [a-z]{2,} [a-z]{2,}/.test(text);
      const allowed = ALLOWED.has(text) || text.startsWith("Lockbox ·") || text.startsWith("(prefers-");
      if (looksLikeText && !allowed) problems.push(`${file.split("/src/")[1]}: ${m[0]}`);
    }
  }
  assert.deepEqual(problems, []);
});
