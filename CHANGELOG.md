# Changelog

All notable changes to Lockbox. Each section is generated from the conventional commits since
the previous release by `scripts/version.mjs set` (decision D-017), and may be edited by hand
before the release is tagged.

## 1.0.1 — 2026-12-18

### Features

- **app:** import a key from a file (40952c8)
- **android:** share files to Lockbox and print the key backup (559dd9e)
- **app:** phone layout and Android save steps (a184957)
- **android:** copy files through app storage with our own plugin (87245b5)
- **android:** add the Android project (6309e7a)
- **app:** build the backend for Android (0aa33a8)

### Fixes

- **app:** keep tapped buttons readable and the top tab bar in view on phones (12d1fd4)
- **android:** offer Lockbox in Open with for the types file managers give .age files (d8f1eb6)
- **app:** make the phone's Back button close See what's inside (ee3507f)
- **app:** hide WebView2's built-in password reveal button (f491b09)
- **app:** keep the unlock passphrase while on the Unlock screen (3676266)

### Documentation

- describe the Android versionCode counter (3afba07)
- describe Android signing, versions and release outputs (aaa3595)
- note Android progress and testing without adb input (ae68d26)
- add a build guide for Nix, Windows (Scoop) and Android (1665e9f)
- list the Android dependencies and toolchain (3fa90fb)
- plan the Android client and record its decisions (b6ac86b)

### Build and packaging

- treat the Android versionCode as a counter raised only for Play uploads (586838e)
- build and sign the Android APK and AAB in the release workflow (847a5aa)
- **android:** sign releases with the upload key and take the version from Cargo (c0f4208)
- **android:** drop the unused instrumented-test dependencies (364b5ac)
- use build tools 36.0.0, the version Gradle expects (e18cc69)
- add an Android nix shell with SDK 36, NDK and JDK 17 (1c2cc75)
- update GitHub actions to their Node 24 versions (ffe9309)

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
