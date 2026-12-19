# Developing Lockbox

Setting up the tools is in [BUILDING.md](BUILDING.md).

## Layout

| Path | What |
|---|---|
| `crates/core` | `lockbox-core`, the library: tar → compress → encrypt pipeline, safe extraction, keys |
| `crates/cli` | `lockbox`, a command-line tool on the same core |
| `crates/ffi` | C ABI (`include/lockbox.h`) for frontends in other languages |
| `app/` | Tauri app (desktop and Android): TypeScript UI in `src/`, Rust backend in `src-tauri/` |
| `docs/` | Manual, design, decisions and plans: see the [index](README.md) |
| `scripts/` | Checks, versioning and release helpers |

## Test

```sh
nix-shell --run scripts/check.sh
```

This runs:

- the Rust tests: core unit tests, round trips, hostile archives, interop with the real `age`
  and `tar` in both directions, CLI end to end, the C smoke test and header freshness check, and
  the app backend tests;
- the UI typecheck and unit tests (`node:test`);
- version consistency, the dependency policy check (`scripts/check-deps.mjs`) and the release
  script tests.

## Command-line tool and C library

```sh
cargo run -p lockbox-cli -- --help
```

After changing `crates/ffi/src/lib.rs`, regenerate the C header:

```sh
cd crates/ffi && cbindgen --config cbindgen.toml --output include/lockbox.h
```

## Translations

The UI is in English and Spanish. All text lives in `app/src/i18n/` and the manual in
`docs/manual*.md`; see [DESIGN §7.1](DESIGN.md#71-languages-d-020) for how to add a language.
