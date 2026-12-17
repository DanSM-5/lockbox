#!/usr/bin/env node
// Fails if a direct dependency isn't documented in docs/DEPENDENCIES.md, or if the UI gained a
// runtime npm dependency (decisions D-008 and D-010). Run from anywhere: node scripts/check-deps.mjs
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const doc = readFileSync(join(root, "docs", "DEPENDENCIES.md"), "utf8");
const problems = [];

const metadata = JSON.parse(
  execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], { cwd: root, maxBuffer: 64 << 20 }).toString(),
);
for (const pkg of metadata.packages) {
  for (const dep of pkg.dependencies) {
    if (dep.path) continue; // our own crates
    if (!doc.includes(`\`${dep.name}\``)) problems.push(`Rust crate \`${dep.name}\` (used by ${pkg.name}) is not in docs/DEPENDENCIES.md`);
  }
}

const pkgJson = JSON.parse(readFileSync(join(root, "app", "package.json"), "utf8"));
for (const name of Object.keys(pkgJson.dependencies ?? {})) {
  problems.push(`npm package \`${name}\` is a runtime dependency of the UI; the UI must not have any (D-008)`);
}
for (const name of Object.keys(pkgJson.devDependencies ?? {})) {
  if (!doc.includes(`\`${name}\``)) problems.push(`npm package \`${name}\` is not in docs/DEPENDENCIES.md`);
}

if (problems.length) {
  console.error(problems.map((p) => `✗ ${p}`).join("\n"));
  process.exit(1);
}
console.log("✓ every direct dependency is documented");
