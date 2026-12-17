# Lockbox

A small desktop app that puts files and folders into **one encrypted file** and gets them back,
built so non-technical people can use it safely. Every file it writes also opens with the
standard command-line tools:

```sh
age -d -i key.txt Photos.tar.gz.age | tar -xzf -
```

- **Encryption:** [age](https://age-encryption.org), with post-quantum keys by default and a
  family recovery key on every file.
- **Compression:** gzip, xz, zstd, bzip2 or none.
- **Platforms:** Linux (X11 and Wayland) and Windows. macOS should work through Tauri but isn't
  tested.

The user manual is [docs/manual.md](docs/manual.md); the app shows it on its Help screen.

## Layout

| Path | What |
|---|---|
| `crates/core` | `lockbox-core`, the library: tar → compress → encrypt pipeline, safe extraction, keys |
| `crates/cli` | `lockbox`, a command-line tool on the same core |
| `crates/ffi` | C ABI (`include/lockbox.h`) for frontends in other languages |
| `app/` | Tauri desktop app: TypeScript UI in `src/`, Rust backend in `src-tauri/` |
| `docs/` | [Design](docs/DESIGN.md), [decision log](docs/DECISIONS.md), [dependencies](docs/DEPENDENCIES.md), [manual](docs/manual.md) |

## Develop

Everything runs inside the Nix shell, which provides Node, cbindgen, the WebKitGTK libraries and
the `age`/`tar` tools used by the interoperability tests. Rust comes from rustup.

```sh
nix-shell
cd app && npm ci          # dev tools only: typescript 7, @tauri-apps/cli, marked
npx tauri dev             # run the app
npx tauri build           # MSI on Windows; AppImage, .deb and .rpm on Linux
```

On WSL the app opens through WSLg. If the window stays blank, try
`WEBKIT_DISABLE_DMABUF_RENDERER=1`.

Command-line tool:

```sh
cargo run -p lockbox-cli -- --help
```

After changing `crates/ffi/src/lib.rs`, regenerate the C header:

```sh
cd crates/ffi && cbindgen --config cbindgen.toml --output include/lockbox.h
```

## Test

```sh
nix-shell --run scripts/check.sh
```

This runs:

- the Rust tests: core unit tests, round trips, hostile archives, interop with the real `age`
  and `tar` in both directions, CLI end to end, the C smoke test and header freshness check, and
  the app backend tests;
- the UI typecheck and unit tests (`node:test`);
- the dependency policy check (`scripts/check-deps.mjs`).

## License

[MIT](LICENSE.md).
