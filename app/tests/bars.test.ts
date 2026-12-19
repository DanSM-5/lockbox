import assert from "node:assert/strict";
import { test } from "node:test";
import { barVariables } from "../src/bars.ts";

test("bar sizes become CSS pixel variables", () => {
  assert.deepEqual(barVariables({ top: 24.5, right: 0, bottom: 48, left: 0 }), {
    "--bar-top": "24.5px",
    "--bar-right": "0px",
    "--bar-bottom": "48px",
    "--bar-left": "0px",
  });
});

test("missing or odd values count as 0", () => {
  assert.deepEqual(barVariables({ top: -3, bottom: Number.NaN, left: "10" as unknown as number, right: 5000 }), {
    "--bar-top": "0px",
    "--bar-right": "0px",
    "--bar-bottom": "0px",
    "--bar-left": "0px",
  });
});
