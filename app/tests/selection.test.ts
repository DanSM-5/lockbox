import { test } from "node:test";
import assert from "node:assert/strict";
import { isInside, mergeItems, removeItem, totals } from "../src/selection.ts";
import type { Item } from "../src/selection.ts";

const item = (path: string, isDir = false, size = 10, files = 1): Item => ({
  path,
  name: path.split(/[\\/]/).pop()!,
  isDir,
  size,
  files,
});

test("isInside handles separators, prefixes and Windows case", () => {
  assert.ok(isInside("/a/b/c.txt", "/a/b"));
  assert.ok(isInside("/a/b/c.txt", "/a/b/"));
  assert.ok(!isInside("/a/bc/d.txt", "/a/b"));
  assert.ok(!isInside("/a/b", "/a/b"));
  assert.ok(isInside("C:\\Users\\Mom\\Docs\\x.pdf", "c:\\users\\mom"));
});

test("duplicates and items inside selected folders are skipped", () => {
  const start = [item("/home/mom/Photos", true, 100, 10)];
  const r = mergeItems(start, [item("/home/mom/Photos"), item("/home/mom/Photos/a.jpg"), item("/home/mom/tax.pdf")]);
  assert.deepEqual(r.items.map((i) => i.path), ["/home/mom/Photos", "/home/mom/tax.pdf"]);
  assert.deepEqual(r.skipped, ["Photos", "a.jpg"]);
});

test("a new folder replaces items it contains", () => {
  const start = [item("/h/Docs/a.txt"), item("/h/Docs/b.txt"), item("/h/other.txt")];
  const r = mergeItems(start, [item("/h/Docs", true, 50, 5)]);
  assert.deepEqual(r.items.map((i) => i.path), ["/h/other.txt", "/h/Docs"]);
  assert.deepEqual(r.skipped, []);
});

test("remove and totals", () => {
  const items = [item("/a", true, 100, 4), item("/b", false, 5, 1)];
  assert.deepEqual(totals(items), { size: 105, files: 5 });
  assert.deepEqual(removeItem(items, "/a").map((i) => i.path), ["/b"]);
  assert.deepEqual(totals([]), { size: 0, files: 0 });
});
