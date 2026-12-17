#!/bin/sh
# Runs every check: Rust tests (core, CLI, C ABI, app backend), UI typecheck and tests,
# and the dependency policy. Run inside `nix-shell` so the interop tools are available.
set -eu
cd "$(dirname "$0")/.."

echo "== Rust tests"
cargo test --workspace

echo "== UI"
(cd app && npm ci --no-audit --no-fund >/dev/null && npm run -s typecheck && npm test)

echo "== Dependencies"
node scripts/check-deps.mjs
