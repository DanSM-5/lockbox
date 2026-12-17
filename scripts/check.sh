#!/bin/sh
# Runs every check: Rust tests (core, CLI, C ABI, app backend), UI typecheck and tests,
# version consistency, the dependency policy and the release scripts' tests.
# Run inside `nix-shell` so the interop tools are available.
set -eu
cd "$(dirname "$0")/.."

echo "== UI (built first: the app crate embeds it)"
(cd app && npm ci --no-audit --no-fund >/dev/null && npm run -s typecheck && npm test && npm run -s build)

echo "== Rust tests"
cargo test --workspace

echo "== Versions, dependencies and release scripts"
node scripts/version.mjs check
node scripts/check-deps.mjs
node --test "scripts/*.test.mjs"
