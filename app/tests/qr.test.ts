import { test } from "node:test";
import assert from "node:assert/strict";
import { qrPath } from "../src/qr.ts";

test("QR paths draw each run of dark modules once, inside the quiet zone", () => {
  // 3×3: a full top row, a single middle module, nothing on the bottom row.
  const path = qrPath({ width: 3, modules: "111" + "010" + "000" });
  assert.equal(path, "M4 4h3v1h-3zM5 5h1v1h-1z");
});

test("an all-light QR has no path", () => {
  assert.equal(qrPath({ width: 2, modules: "0000" }), "");
});

test("runs end at the row edge and don't wrap to the next row", () => {
  assert.equal(qrPath({ width: 2, modules: "01" + "10" }), "M5 4h1v1h-1zM4 5h1v1h-1z");
});
