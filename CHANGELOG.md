# Changelog

All notable changes to Lockbox. Each section is generated from the conventional commits since
the previous release by `scripts/version.mjs set` (decision D-017), and may be edited by hand
before the release is tagged.

## 1.0.0 — 2026-12-17

### Features

- **app:** add a Settings page for language, theme and default compression (e9c9c34)
- **app:** move all UI text into English and Spanish dictionaries (14ad5a4)
- **app:** store preferences generically and report errors and warnings as codes (f3bd557)
- **core:** report unlock warnings as data and mixed key kinds as an error code (b528561)
- **app:** add vanilla TypeScript UI (81d2d45)
- **app:** add Tauri backend with key store and lock/unlock commands (69b83b3)
- **ffi:** add C ABI with generated header and C smoke test (5a24ec9)
- **cli:** add lockbox command-line tool (f8f0f4e)
- **core:** add streaming lock/unlock pipeline with age encryption (18cc829)

### Fixes

- **core:** report listing progress per entry and honour late cancels (7c622b6)
- **core:** put the duplicate counter before a file's extension (3629105)

### Documentation

- list CI actions and tools in the dependency record (1a9add4)
- describe languages, settings, versioning and releases (cb23f80)
- record Spanish style and the default compression setting (0240337)
- translate the manual into Spanish and show it in the UI language (c5a225b)
- record versioning, release, i18n and settings decisions (89cb10a)
- add README with build, run and test instructions (01c2deb)
- align design and decision log with the implementation (2098cdd)
- track dependencies and check them with a script (70cca71)
- add user manual shown in the Help screen (9b3c769)
- record app identifier and Linux package decisions (2f580fc)
- describe the C ABI as built (5c6e0c8)
- record post-quantum key decision (D-012) (6c1e4e3)
- add design, decision log and app icon (8fd363d)

### Tests

- **app:** add UI unit tests with node:test (1159d79)
- **core:** add round-trip, hostile archive and age CLI interop tests (d8e664b)

### Build and packaging

- add manually dispatched release workflow (a0fd9db)
- build the UI before the Rust tests in the check script (74b61d6)
- check versions and release scripts in the check script (92daa1f)
- add version script with changelog generation (5445f93)
- add script that runs every check (ea58d50)
- make the npm Tauri CLI work inside nix-shell (d897ba5)
- add nix development shell (8374635)

### Other changes

- inital commit (4711de2)
