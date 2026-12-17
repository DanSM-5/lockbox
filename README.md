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
- **Platforms:** Linux (X11 and Wayland) and Windows. macOS builds in CI but isn't tested.
- **Languages:** English and Spanish, following the system; light and dark themes.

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
- version consistency, the dependency policy check (`scripts/check-deps.mjs`) and the release
  script tests.

## Translations

The UI is in English and Spanish. All text lives in `app/src/i18n/` and the manual in
`docs/manual*.md`; see [DESIGN §7.1](docs/DESIGN.md#71-languages-d-020) for how to add a
language.

## Versions and releases

The version lives in one place: `[workspace.package] version` in the root `Cargo.toml`.

```sh
node scripts/version.mjs              # current version
node scripts/version.mjs set 0.2.0    # bump everywhere + new CHANGELOG.md section
node scripts/version.mjs check        # fail if any version field disagrees
```

To release: review `CHANGELOG.md`, commit, tag (`git tag -a v0.2.0 -m "Lockbox 0.2.0"`),
push, then run **Actions → Release** on the tag with *publish* ticked. That creates a draft
GitHub release with the Windows MSI, the Linux AppImage/.deb/.rpm, the macOS dmg and the
CLI + C library archives. The workflow can also build any branch or commit without publishing.
Details: [DESIGN §10.1](docs/DESIGN.md#101-versions-and-releases-d-016-to-d-019).

## License

[MIT](LICENSE.md).
