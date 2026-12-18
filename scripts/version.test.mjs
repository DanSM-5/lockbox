import { test } from "node:test";
import assert from "node:assert/strict";
import { cargoVersion, changelogSection, compareSemver, derivedVersionCode, insertSection, nextVersionCode, parseCommit, parseSemver, sectionFor } from "./version.mjs";

test("semver parsing and ordering", () => {
  assert.deepEqual(parseSemver("0.2.10"), { major: 0, minor: 2, patch: 10, pre: null });
  assert.equal(parseSemver("0.2"), null);
  assert.equal(parseSemver("v0.2.0"), null);
  assert.ok(compareSemver("0.10.0", "0.9.9") > 0);
  assert.ok(compareSemver("0.2.0-rc.1", "0.2.0") < 0);
  assert.equal(compareSemver("1.0.0", "1.0.0"), 0);
});

test("the Android versionCode follows the version and never goes down", () => {
  assert.equal(derivedVersionCode("1.0.1"), 1000001);
  assert.equal(derivedVersionCode("2.13.7"), 2013007);
  assert.equal(nextVersionCode("1.0.1", 1000000), 1000001);
  // After android-bump re-uploads of 1.0.0 (1000000 → 1000003), 1.0.1 still goes up.
  assert.equal(nextVersionCode("1.0.1", 1000003), 1000004);
  assert.equal(nextVersionCode("1.1.0", null), 1001000);
});

test("the workspace version is read from [workspace.package] only", () => {
  const toml = '[workspace]\nmembers = []\n\n[workspace.package]\nversion = "0.3.1"\nedition = "2024"\n\n[workspace.dependencies]\nage = { version = "0.13" }\n';
  assert.equal(cargoVersion(toml), "0.3.1");
});

test("conventional commits are parsed", () => {
  assert.deepEqual(parseCommit("feat(app): add Spanish"), { type: "feat", scope: "app", breaking: false, description: "add Spanish" });
  assert.equal(parseCommit("fix!: drop old format").breaking, true);
  assert.equal(parseCommit("refactor: x", "BREAKING CHANGE: settings moved").breaking, true);
  assert.equal(parseCommit("Merge branch main"), null);
});

test("changelog sections group commits and skip chores", () => {
  const md = changelogSection("0.2.0", "2026-12-17", [
    { hash: "aaaaaaaaaa", subject: "feat(app): add Spanish", body: "" },
    { hash: "bbbbbbbbbb", subject: "fix(core): keep names", body: "" },
    { hash: "cccccccccc", subject: "chore: tidy", body: "" },
    { hash: "dddddddddd", subject: "chore(release): v0.1.0", body: "" },
    { hash: "eeeeeeeeee", subject: "feat!: new key format", body: "" },
    { hash: "ffffffffff", subject: "Update readme", body: "" },
  ]);
  assert.match(md, /^## 0\.2\.0 — 2026-12-17\n/);
  assert.match(md, /### Breaking changes\n\n- new key format \(eeeeeee\)/);
  assert.match(md, /### Features\n\n- \*\*app:\*\* add Spanish \(aaaaaaa\)/);
  assert.match(md, /### Fixes\n\n- \*\*core:\*\* keep names/);
  assert.match(md, /### Other changes\n\n- Update readme/);
  assert.ok(!md.includes("tidy") && !md.includes("v0.1.0"));
  assert.ok(md.indexOf("Breaking") < md.indexOf("Features"));
});

test("sections are inserted newest first and can be read back", () => {
  let log = insertSection(null, "0.1.0", "## 0.1.0 — 2026-12-01\n\n### Features\n\n- first\n");
  log = insertSection(log, "0.2.0", "## 0.2.0 — 2026-12-17\n\n### Fixes\n\n- second\n");
  assert.ok(log.startsWith("# Changelog"));
  assert.ok(log.indexOf("## 0.2.0") < log.indexOf("## 0.1.0"));
  assert.equal(sectionFor(log, "0.1.0"), "### Features\n\n- first\n");
  // Setting the same version again replaces its section.
  log = insertSection(log, "0.2.0", "## 0.2.0 — 2026-12-18\n\n### Fixes\n\n- third\n");
  assert.equal((log.match(/## 0\.2\.0/g) ?? []).length, 1);
  assert.equal(sectionFor(log, "0.2.0"), "### Fixes\n\n- third\n");
  assert.equal(sectionFor(log, "9.9.9"), null);
});
