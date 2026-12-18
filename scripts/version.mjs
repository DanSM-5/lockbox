#!/usr/bin/env node
// Versioning (D-016) and changelog (D-017). The root Cargo.toml [workspace.package] version is
// the single source of truth; this script keeps every other version field in step with it:
// app/package.json (and its lock file), and the Android versionCode in tauri.android.conf.json.
//
//   node scripts/version.mjs                  print the current version
//   node scripts/version.mjs check            fail if any version field disagrees
//   node scripts/version.mjs set 1.2.0        bump everywhere and add a CHANGELOG.md section
//                                             (from conventional commits since the last tag)
//   node scripts/version.mjs android-bump     add 1 to the Android versionCode only (D-033), for
//                                             another Play upload of the same version
//   node scripts/version.mjs notes 1.2.0      print that version's CHANGELOG section
//
// A new major version needs --allow-major (D-022: breaking changes to the file format, CLI or C ABI).
//
// Android versionCode: Play needs it to grow with every upload. `set` makes it
// major × 1,000,000 + minor × 1,000 + patch, or one more than the current code if that's higher
// (after android-bump), so it never goes down.

import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const path = (p) => join(root, p);
const read = (p) => readFileSync(path(p), "utf8");

const SEMVER = /^(\d+)\.(\d+)\.(\d+)(?:-([0-9A-Za-z.-]+))?$/;
const WORKSPACE_VERSION = /(\[workspace\.package\][^[]*?\nversion = ")([^"]+)(")/;

export function parseSemver(v) {
  const m = SEMVER.exec(v);
  if (!m) return null;
  return { major: +m[1], minor: +m[2], patch: +m[3], pre: m[4] ?? null };
}

/** Negative if a < b, 0 if equal, positive if a > b (pre-releases sort before releases). */
export function compareSemver(a, b) {
  const x = parseSemver(a);
  const y = parseSemver(b);
  for (const k of ["major", "minor", "patch"]) if (x[k] !== y[k]) return x[k] - y[k];
  if (x.pre === y.pre) return 0;
  if (x.pre === null) return 1;
  if (y.pre === null) return -1;
  return x.pre < y.pre ? -1 : 1;
}

const ANDROID_CONF = "app/src-tauri/tauri.android.conf.json";

/** The versionCode a version gets: major × 1,000,000 + minor × 1,000 + patch. */
export function derivedVersionCode(version) {
  const v = parseSemver(version);
  return v.major * 1_000_000 + v.minor * 1_000 + v.patch;
}

/** The versionCode for a new version: never lower than, nor equal to, the current one. */
export function nextVersionCode(version, current) {
  return Math.max(derivedVersionCode(version), (current ?? 0) + 1);
}

function androidVersionCode() {
  return JSON.parse(read(ANDROID_CONF)).bundle?.android?.versionCode ?? null;
}

function writeAndroidVersionCode(code) {
  const json = JSON.parse(read(ANDROID_CONF));
  json.bundle ??= {};
  json.bundle.android ??= {};
  json.bundle.android.versionCode = code;
  writeFileSync(path(ANDROID_CONF), JSON.stringify(json, null, 2) + "\n");
}

export function cargoVersion(toml = read("Cargo.toml")) {
  const m = WORKSPACE_VERSION.exec(toml);
  if (!m) throw new Error("no [workspace.package] version in Cargo.toml");
  return m[2];
}

/** Every place a version lives, and what it says. */
function versionFields() {
  const pkg = JSON.parse(read("app/package.json"));
  const lock = JSON.parse(read("app/package-lock.json"));
  const tauri = JSON.parse(read("app/src-tauri/tauri.conf.json"));
  return {
    "Cargo.toml": cargoVersion(),
    "app/package.json": pkg.version,
    "app/package-lock.json": lock.version,
    'app/package-lock.json packages[""]': lock.packages?.[""]?.version,
    "app/src-tauri/tauri.conf.json": tauri.version ?? "(reads Cargo.toml)",
  };
}

export function check() {
  const fields = versionFields();
  const want = fields["Cargo.toml"];
  const bad = Object.entries(fields).filter(([k, v]) => k !== "app/src-tauri/tauri.conf.json" && v !== want);
  if (fields["app/src-tauri/tauri.conf.json"] !== "(reads Cargo.toml)") bad.push(["app/src-tauri/tauri.conf.json", "must not set a version"]);
  const code = androidVersionCode();
  if (!Number.isInteger(code) || code < derivedVersionCode(want)) {
    bad.push([`${ANDROID_CONF} bundle.android.versionCode`, `${code} (must be at least ${derivedVersionCode(want)})`]);
  }
  return { version: want, bad };
}

// ---- Changelog

const SECTIONS = [
  ["breaking", "Breaking changes"],
  ["feat", "Features"],
  ["fix", "Fixes"],
  ["perf", "Performance"],
  ["docs", "Documentation"],
  ["refactor", "Refactoring"],
  ["test", "Tests"],
  ["build", "Build and packaging"],
  ["ci", "Build and packaging"],
  ["other", "Other changes"],
];

/** Parses "type(scope)!: description" (+ body), or null for commits that don't follow it. */
export function parseCommit(subject, body = "") {
  const m = /^(\w+)(?:\(([^)]+)\))?(!)?: (.+)$/.exec(subject.trim());
  if (!m) return null;
  return {
    type: m[1].toLowerCase(),
    scope: m[2] ?? null,
    breaking: m[3] === "!" || /^BREAKING[ -]CHANGE: /m.test(body),
    description: m[4],
  };
}

/** Markdown for one version, from [{ hash, subject, body }]. Release commits and chores are left out. */
export function changelogSection(version, date, commits) {
  const groups = new Map();
  for (const c of commits) {
    const p = parseCommit(c.subject, c.body);
    if (p && (p.type === "chore" || p.type === "style")) continue;
    if (/^chore\(release\)/.test(c.subject)) continue;
    const key = !p ? "other" : p.breaking ? "breaking" : SECTIONS.some(([k]) => k === p.type) ? p.type : "other";
    const title = SECTIONS.find(([k]) => k === key)[1];
    const text = p ? `${p.scope ? `**${p.scope}:** ` : ""}${p.description}` : c.subject;
    if (!groups.has(title)) groups.set(title, []);
    groups.get(title).push(`- ${text} (${c.hash.slice(0, 7)})`);
  }
  const out = [`## ${version} — ${date}`, ""];
  const titles = [...new Set(SECTIONS.map(([, t]) => t))].filter((t) => groups.has(t));
  if (titles.length === 0) out.push("No notable changes.", "");
  for (const t of titles) out.push(`### ${t}`, "", ...groups.get(t), "");
  return out.join("\n");
}

const CHANGELOG_HEADER = `# Changelog

All notable changes to Lockbox. Each section is generated from the conventional commits since
the previous release by \`scripts/version.mjs set\` (decision D-017), and may be edited by hand
before the release is tagged.
`;

/** Inserts a section after the header, replacing an existing section for the same version. */
export function insertSection(changelog, version, section) {
  const text = changelog?.startsWith("# Changelog") ? changelog : CHANGELOG_HEADER;
  const [head, ...rest] = text.split(/\n(?=## )/);
  const kept = rest.filter((s) => !s.startsWith(`## ${version} `));
  return [head.trimEnd() + "\n", section.trimEnd() + "\n", ...kept.map((s) => s.trimEnd() + "\n")].join("\n");
}

/** The body of one version's section (for release notes), or null. */
export function sectionFor(changelog, version) {
  const part = changelog.split(/\n(?=## )/).find((s) => s.startsWith(`## ${version} `));
  return part ? part.split("\n").slice(1).join("\n").trim() + "\n" : null;
}

function git(...args) {
  return execFileSync("git", args, { cwd: root, stdio: ["ignore", "pipe", "pipe"] }).toString();
}

function commitsSinceLastTag() {
  let range = "HEAD";
  try {
    range = `${git("describe", "--tags", "--abbrev=0", "--match", "v*").trim()}..HEAD`;
  } catch {
    // No release yet: everything so far.
  }
  return git("log", "--no-merges", "--format=%H%x1f%s%x1f%b%x1e", range)
    .split("\x1e")
    .map((r) => r.trim())
    .filter(Boolean)
    .map((r) => {
      const [hash, subject, body] = r.split("\x1f");
      return { hash, subject, body: body ?? "" };
    });
}

// ---- Commands

function set(version, allowMajor) {
  const v = parseSemver(version);
  if (!v) throw new Error(`"${version}" is not a version like 1.2.0`);
  const current = cargoVersion();
  if (v.major > parseSemver(current).major && !allowMajor) {
    throw new Error(`${version} is a new major version: pass --allow-major if it really breaks the file format, CLI or C ABI (D-022)`);
  }
  if (compareSemver(version, current) <= 0) throw new Error(`${version} is not newer than ${current}`);

  writeFileSync(path("Cargo.toml"), read("Cargo.toml").replace(WORKSPACE_VERSION, `$1${version}$3`));
  for (const file of ["app/package.json", "app/package-lock.json"]) {
    const json = JSON.parse(read(file));
    json.version = version;
    if (json.packages?.[""]) json.packages[""].version = version;
    writeFileSync(path(file), JSON.stringify(json, null, 2) + "\n");
  }
  const code = nextVersionCode(version, androidVersionCode());
  writeAndroidVersionCode(code);
  // Refresh Cargo.lock's entries for our own crates (no network needed).
  execFileSync("cargo", ["update", "--workspace", "--offline", "--quiet"], { cwd: root, stdio: "inherit" });

  const date = new Date().toISOString().slice(0, 10);
  const changelog = existsSync(path("CHANGELOG.md")) ? read("CHANGELOG.md") : null;
  writeFileSync(path("CHANGELOG.md"), insertSection(changelog, version, changelogSection(version, date, commitsSinceLastTag())));

  console.log(`Version set to ${version} (Android versionCode ${code}). Review CHANGELOG.md, then:

  git commit -am "chore(release): v${version}"
  git tag -a v${version} -m "Lockbox ${version}"
  git push origin HEAD v${version}

and run the Release workflow on the tag with "publish" ticked.`);
}

function main(argv) {
  const [cmd, arg] = argv.filter((a) => !a.startsWith("--"));
  switch (cmd) {
    case undefined:
      console.log(cargoVersion());
      return 0;
    case "check": {
      const { version, bad } = check();
      if (bad.length === 0) {
        console.log(`✓ version ${version} everywhere`);
        return 0;
      }
      for (const [file, v] of bad) console.error(`✗ ${file}: ${v} (Cargo.toml says ${version})`);
      console.error("Fix with: node scripts/version.mjs set <version>, or edit the file.");
      return 1;
    }
    case "set":
      if (!arg) throw new Error("usage: version.mjs set X.Y.Z [--allow-major]");
      set(arg, argv.includes("--allow-major"));
      return 0;
    case "android-bump": {
      const code = (androidVersionCode() ?? derivedVersionCode(cargoVersion())) + 1;
      writeAndroidVersionCode(code);
      console.log(`Android versionCode is now ${code} (version stays ${cargoVersion()}). Commit it and build again for Play.`);
      return 0;
    }
    case "notes": {
      const notes = existsSync(path("CHANGELOG.md")) ? sectionFor(read("CHANGELOG.md"), arg ?? cargoVersion()) : null;
      if (!notes) {
        console.error(`CHANGELOG.md has no section for ${arg ?? cargoVersion()}`);
        return 1;
      }
      process.stdout.write(notes);
      return 0;
    }
    default:
      throw new Error(`unknown command "${cmd}" (use check, set, android-bump or notes)`);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  try {
    process.exitCode = main(process.argv.slice(2));
  } catch (e) {
    console.error(`✗ ${e.message}`);
    process.exitCode = 1;
  }
}
