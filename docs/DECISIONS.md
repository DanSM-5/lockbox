# Decision log

Every significant decision is recorded here: what was decided, why, and what was rejected.
Entries are never deleted; if a decision changes, mark the old one **Superseded by D-NNN** and
add a new entry. Details live in [DESIGN.md](DESIGN.md); this file is the index of *choices*.

| ID | Date | Decision | Status |
|---|---|---|---|
| D-001 | 2026-12-17 | Core in Rust, exposed through a C ABI | Accepted |
| D-002 | 2026-12-17 | age is the first encryption protocol; OpenPGP later | Accepted |
| D-003 | 2026-12-17 | Pipeline is tar → compress → encrypt, named `name.tar.<comp>.age` (GNU tar format, see amendment) | Accepted |
| D-004 | 2026-12-17 | Compression: gzip (default), xz, zstd, bzip2, none. zip, 7z and lzma dropped | Accepted |
| D-005 | 2026-12-17 | Key model: each user's own key + a family recovery key on every file | Accepted |
| D-006 | 2026-12-17 | Product name: Lockbox | Accepted |
| D-007 | 2026-12-17 | Windows installers: MSI (primary) and MSIX (optional) | Accepted |
| D-008 | 2026-12-17 | UI: Tauri 2 + vanilla TypeScript 7, no framework or bundler | Accepted |
| D-009 | 2026-12-17 | Keep the C ABI (`lockbox-ffi`) for future frontends | Accepted |
| D-010 | 2026-12-17 | Dependencies: minimal, bundled into the binary, all tracked | Accepted |
| D-011 | 2026-12-17 | User manual is `docs/manual.md`, shown in an in-app Help screen | Accepted |
| D-012 | 2026-12-17 | Post-quantum age keys by default; classic and SSH keys still accepted | Accepted |
| D-013 | 2026-12-17 | App identifier `io.github.DanSM-5.lockbox` | Accepted |
| D-014 | 2026-12-17 | Linux packages: AppImage, .deb and .rpm | Accepted |
| D-015 | 2026-12-17 | License: MIT | Accepted |
| D-016 | 2026-12-17 | Version source of truth: Cargo workspace; pre-1.0 until the owner says so | Accepted |
| D-017 | 2026-12-17 | Changelog generated from conventional commits by our own script | Accepted |
| D-018 | 2026-12-17 | Releases: manual workflow, any ref, optional draft release for tags | Accepted |
| D-019 | 2026-12-17 | Release targets: Windows MSI, Linux packages, macOS universal dmg, CLI + C library archives | Accepted |
| D-020 | 2026-12-17 | UI text in per-language dictionaries; English and Spanish; follows the system | Accepted |
| D-021 | 2026-12-17 | Settings page with generic persisted preferences; theme follows the system | Accepted |
| D-022 | 2026-12-17 | First release is 1.0.0 | Accepted |
| D-023 | 2026-12-17 | Android client on Google Play; package `io.github.dansm5.lockbox` | Accepted |
| D-024 | 2026-12-17 | Android signing: Play App Signing; CI signs with the owner's upload key, owner uploads | Accepted |
| D-025 | 2026-12-17 | Android file access: copy through app storage with our own Kotlin plugin | Accepted |
| D-026 | 2026-12-17 | Android 7.0+ (API 24), targets API 36; arm64, armv7 and x86_64 | Accepted |
| D-027 | 2026-12-17 | Android extras: Share to Lockbox, print the key backup, APK on GitHub releases | Accepted |
| D-028 | 2026-12-17 | Phone layout: tab bar, bottom or top as an Android-only setting | Accepted |
| D-029 | 2026-12-17 | Android toolchain from nix-shell; build guide for nix and Windows (Scoop) | Accepted |
| D-030 | 2026-12-17 | Android testing: owner's phone over adb; CI runs tests that need no emulator | Accepted |
| D-031 | 2026-12-17 | Privacy policy and Play listing (English + Spanish) kept in the repo | Accepted |
| D-032 | 2026-12-17 | Android auto backup includes the protected key and settings | Accepted |
| D-033 | 2026-12-18 | Android versionCode is a counter, raised by 1 for each Play upload | Accepted |
| D-034 | 2026-12-18 | Share keys by QR code: show on desktop and Android, scan on Android, read from images everywhere | Accepted |
| D-035 | 2026-12-18 | Private key QR is protected by a one-time transfer code | Accepted |
| D-036 | 2026-12-18 | QR encoding: public keys in capitals, no compression | Accepted |
| D-037 | 2026-12-18 | QR libraries: `qrcode` and `rqrr` (Rust), ZXing + CameraX (Android), all offline | Accepted |
| D-038 | 2026-12-18 | OS authentication before revealing or changing the private key, on top of the passphrase | Accepted |
| D-039 | 2026-12-18 | Android release builds have no internet permission | Accepted |
| D-040 | 2026-12-18 | Play listing: title "Lockbox Encrypt", English and Spanish screenshots in the light theme | Accepted |
| D-041 | 2026-12-18 | Play target audience: 13 and over | Accepted |
| D-042 | 2026-12-18 | Android passes the system bar sizes to the page; the system buttons stay visible | Accepted |
| D-043 | 2026-12-18 | Release files are named `Lockbox_<version>_<platform>.<ext>` | Accepted |

---

## D-001 — Core in Rust, exposed through a C ABI

- **Decision:** `lockbox-core` is a Rust library with no UI or FFI code. `lockbox-ffi` wraps it in
  an `extern "C"` API; `cbindgen` generates `include/lockbox.h`. That header is the only contract
  for any frontend written in another language.
- **Why:** mature age implementation (`age` crate), pure-Rust crates for tar and all codecs,
  clean C ABI with no embedded runtime, memory safety when parsing untrusted archives,
  cross-compiles to Windows from WSL.
- **Rejected:** Go (c-shared embeds a runtime; poor as an FFI library), C/C++ (unsafe parsing,
  more dependency work).

## D-002 — age first, OpenPGP later

- **Decision:** ship with age (post-quantum and X25519 keys, passphrase mode, SSH recipients;
  see D-012). Add OpenPGP as a second
  `CipherBackend`, using the pure-Rust `pgp` crate.
- **Why:** age is simpler for users and has no keyring/trust model to explain.
- **Rejected for now:** Sequoia (LGPL + Nettle build on Windows), shelling out to GnuPG as a
  requirement.

## D-003 — tar → compress → encrypt

- **Decision:** archives are PAX tar, optionally compressed, then encrypted. The file name lists
  every layer (`Photos.tar.gz.age`) so `age -d … | tar -x…` recovers it without Lockbox.
  Decryption detects formats by magic bytes, never by extension.
- **Why:** the "readable with standard tools" requirement.
- **Amended (2026-12-17):** the implementation writes the **GNU** tar format rather than PAX,
  because that is what the `tar` crate produces for long names. GNU tar, bsdtar and Windows'
  `tar.exe` all read it, and the interop tests confirm it with GNU tar. Switching to PAX would
  mean writing PAX headers by hand; raise it if strict POSIX output matters.

## D-004 — Compression options

- **Decision:** gzip ("Standard", default), xz ("Smaller"), zstd ("Faster"), none; bzip2 under
  Advanced.
- **Dropped:** zip and 7z (archive formats, not stream compressors: `.tar.zip` is not a format
  `tar` reads, and 7z can't be piped), lzma (legacy container superseded by xz).
- **Added:** zstd.
- **Agreed by:** project owner, 2026-12-17.

## D-005 — Key model

- **Decision:** each person has their own age key (stored passphrase-protected in the app's
  config folder). Every file is also encrypted to a **family recovery key** held by the project
  owner, so a lost key is recoverable. Passphrase-only mode remains available as an option.
  Key generation ends with a printable backup (key text, QR code, CLI recovery commands).
- **Agreed by:** project owner, 2026-12-17.

## D-006 — Name

- **Decision:** the product is called **Lockbox** (crates `lockbox-core`, `lockbox-ffi`,
  `lockbox-cli`; C prefix `lb_`).
- **Agreed by:** project owner, 2026-12-17.

## D-007 — Windows installers: MSI and MSIX

- **Decision:** build an **MSI with WiX Toolset** as the primary Windows installer, and an MSIX
  as an optional second package. Inno Setup `.exe` is dropped.
- **Why:** MSI works everywhere MSIX is awkward: it needs no sideloading trust for a
  self-signed certificate, it can be deployed by Group Policy/Intune, it installs cleanly on
  locked-down or older Windows 10 builds, and it can register the `.age` file association and
  Explorer context menu without MSIX's restrictions. MSIX stays available for clean
  updates/uninstall and the Microsoft Store.
- **How:** WiX v5+ (`wix build`) on Windows/CI. It packages the app folder plus app-local
  MSVC runtime DLLs, a Start-menu shortcut and the `.age` association. Offer per-user
  install (no admin prompt; best for parents) and per-machine install (for managed
  machines). Both packages are code-signed to avoid SmartScreen warnings. `msitools`/`wixl` can
  build a simpler MSI from Linux if a Windows build host is ever unavailable.
- **Requested by:** project owner, 2026-12-17.

## D-008 — UI: Tauri + vanilla TypeScript 7

- **Decision:** the desktop app is Tauri 2. The UI is plain TypeScript + HTML/CSS with no
  framework and no bundler: TypeScript 7 (`tsc`, the Go-based compiler) emits ES modules that the
  webview loads directly. The UI reaches the backend through Tauri's global API
  (`withGlobalTauri`), so no npm package ships at runtime.
- **Why:** the owner's background is JS/web, so the UI code is easy to understand and maintain;
  the Rust core is called directly; small bundles; MSI built in (D-007).
- **Rejected:** Flutter (second language, Dart), all-Rust UI (less polished),
  Electron (bundles Chromium), React Native (no Linux), UI frameworks (not needed for a few screens).
- **Accepted risk:** on Linux the app depends on the distro's WebKitGTK.
- **Agreed by:** project owner, 2026-12-17.

## D-009 — Keep the C ABI

- **Decision:** build `lockbox-ffi` (C header via `cbindgen`, C smoke test) alongside the app,
  even though the Tauri app calls `lockbox-core` directly.
- **Why:** keep the door open for a frontend in another language.
- **Agreed by:** project owner, 2026-12-17.

## D-010 — Dependency policy

- **Decision:**
  1. Add a dependency only when writing it ourselves would be unreasonable (crypto, codecs,
     tar, Tauri). Prefer the standard library and small hand-written helpers otherwise
     (argument parsing, errors, test helpers).
  2. Everything is **bundled into the binary**: pure-Rust crates or C libraries compiled from
     vendored source and linked statically. The installed app needs nothing from the system
     except the OS webview (WebView2 / WebKitGTK).
  3. Versions are pinned by `Cargo.lock` and `package-lock.json`.
  4. Every direct dependency is listed in [DEPENDENCIES.md](DEPENDENCIES.md) with its purpose,
     license and how it ships; `scripts/check-deps.mjs` fails if one is missing.
- **Agreed by:** project owner, 2026-12-17.

## D-011 — User manual in the app

- **Decision:** the manual is written in `docs/manual.md`. At build time it is converted to HTML
  and embedded in the UI's Help screen, so it works offline. The Markdown converter is a
  build-time-only dependency.
- **Agreed by:** project owner, 2026-12-17.

## D-012 — Key type

- **Decision:** Lockbox generates **post-quantum hybrid keys** (ML-KEM-768 + X25519,
  `age1pq1…`) for each person and for the family recovery key. Classic X25519 (`age1…`) and SSH
  public keys are still accepted as recipients, and SSH support stays enabled despite its extra
  crates (RSA, AES, bcrypt-pbkdf).
- **Why:** family archives live for decades; post-quantum keys protect them against "record now,
  decrypt later". age refuses to mix post-quantum and classic recipients in one file, so Lockbox
  checks this before locking and explains it.
- **Consequence:** command-line recovery needs age ≥ 1.3. Public keys are about 2,000 characters,
  so they are shared by copy/paste or file, not read aloud.
- **Agreed by:** project owner, 2026-12-17.

## D-013 — App identifier

- **Decision:** `io.github.DanSM-5.lockbox`, matching where the project is published
  (github.com/DanSM-5).
- **Why it matters:** it names the per-user config folder holding the protected key
  (`~/.config/io.github.DanSM-5.lockbox/`, `%APPDATA%\io.github.DanSM-5.lockbox\`) and the
  package IDs. Changing it later moves people's keys, so it is fixed now.
- **Agreed by:** project owner, 2026-12-17.

## D-014 — Linux package formats

- **Decision:** `tauri build` produces AppImage, .deb and .rpm on Linux (MSI on Windows, D-007).
- **Notes:** AppImage bundles WebKitGTK and runs across distros; .deb/.rpm use the system
  WebKitGTK. Flatpak, if wanted later, needs its own manifest outside Tauri.
- **Agreed by:** project owner, 2026-12-17.

## D-015 — License

- **Decision:** MIT, in `LICENSE.md`; all manifests declare `MIT`.
- **Agreed by:** project owner, 2026-12-17.

## D-016 — Versioning

- **Decision:** the root `Cargo.toml` `[workspace.package] version` is the single source of
  truth for every crate and the app. `tauri.conf.json` has no version of its own (Tauri reads
  Cargo's). `app/package.json` is kept in sync by `scripts/version.mjs set X.Y.Z`, and
  `scripts/version.mjs check` (part of `scripts/check.sh`) fails if anything drifts.
- Releases are git tags `vX.Y.Z` (semver). The project stays on 0.x until the owner declares
  1.0.0; the script refuses to set 1.0.0 or above without `--allow-major`.
- **Agreed by:** project owner, 2026-12-17.

## D-017 — Changelog

- **Decision:** `scripts/version.mjs set` generates the new version's section of `CHANGELOG.md`
  from the conventional commits since the previous tag (Features, Fixes, Documentation, …).
  The release workflow uses that section as the release notes. No external tool.
- **Agreed by:** project owner, 2026-12-17.

## D-018 — Release workflow

- **Decision:** one manually dispatched GitHub workflow. Inputs: any ref (branch, tag or SHA)
  and a `publish` boolean. It always builds and uploads the artifacts to the run. When
  `publish` is set **and** the ref is a `vX.Y.Z` tag matching the Cargo version, it creates a
  **draft** GitHub release with the artifacts attached, marked **pre-release** while the
  version is below 1.0.0. The owner reviews and publishes it by hand.
- **Agreed by:** project owner, 2026-12-17.

## D-019 — Release targets

- **Decision:** Windows x64 MSI; Linux x64 AppImage, .deb and .rpm; macOS universal .dmg; and
  archives with the `lockbox` CLI and the C library (`lockbox_ffi` + `lockbox.h`) for each OS.
- **Not yet:** code signing. Windows shows a SmartScreen warning; macOS needs right-click → Open.
- **Agreed by:** project owner, 2026-12-17.
- **Amended 2026-12-18:** Android added: a signed `.aab` (for Play) and universal `.apk`
  (D-023, D-027).

## D-020 — Internationalisation

- **Decision:** every string the UI shows lives in a per-language dictionary
  (`app/src/i18n/en.ts`, `es.ts`); English is the reference and other languages must provide
  every key (checked by the TypeScript compiler). The language follows the system when it is
  supported, otherwise English, and can be set on the Settings page. The manual is translated
  too (`docs/manual.es.md`). Adding a language means adding one dictionary and one manual.
- **Spanish style:** neutral Latin American Spanish, addressing the user as "tú". Terms:
  *clave* (key), *frase de contraseña* (passphrase), *bloquear / desbloquear* (lock / unlock).
- **Default compression** moved from "whatever was last picked on the Lock page" to a setting
  (D-021); picking a different compression on the Lock page applies to that file only.
- Backend messages that reach the UI are codes, never English sentences, so the UI can
  translate them; only technical details (OS error text, paths) are shown as-is.
- **Agreed by:** project owner, 2026-12-17.

## D-021 — Settings and theme

- **Decision:** a Settings page. Preferences are stored generically as key → JSON value in
  `settings.json`; the UI declares each preference (key, allowed values, default) in one place,
  so new settings need no backend change. First preferences: language, theme, default
  compression.
- **Theme:** light, dark or system (the default). "System" follows the OS and updates live; if
  the system preference can't be read, light is used.
- **Agreed by:** project owner, 2026-12-17.

## D-022 — First release is 1.0.0

- **Decision:** the owner declared the project ready; the first release is tagged `v1.0.0`
  (D-016's pre-1.0 rule ends here). From now on, versions follow semver from 1.0.0:
  breaking changes to the file format, CLI or C ABI need a major version.
- **Agreed by:** project owner, 2026-12-17.

## D-023 — Android client

- **Decision:** an Android app built from the same Tauri project and published on Google Play
  under the owner's personal account (created before Nov 2023, so Play's 12-tester closed-test
  rule doesn't apply). Package name `io.github.dansm5.lockbox`.
- **Why a different ID:** Android package names can't contain `-`. The desktop keeps
  `io.github.DanSM-5.lockbox` (D-013), so nobody's key folder moves. The package name is
  permanent once published.
- **Agreed by:** project owner, 2026-12-17.

## D-024 — Android signing and upload

- **Decision:** Play App Signing: Google holds the app-signing key; the owner generates and keeps
  the **upload key**. The keystore and its passwords are GitHub secrets; the release workflow
  builds a signed `.aab` and attaches it, and the owner uploads it in Play Console.
- **Rejected:** uploading from CI (needs a service account and an upload action); signing by
  hand.
- **Agreed by:** project owner, 2026-12-17.

## D-025 — Android file access

- **Decision:** Android hands out `content://` URIs, not paths, and the dialog plugin can't pick
  folders. A small Kotlin plugin of our own copies picked files and folders into the app's
  private cache, the core runs unchanged on paths, and results are copied out to a file or
  folder chosen with Android's own picker. The cache is cleared after each job and at start-up.
- **Trade-off:** needs temporary space about the size of the files.
- **Rejected:** refactoring the core to work on streams/file descriptors.
- **Agreed by:** project owner, 2026-12-17.

## D-026 — Android versions and CPU types

- **Decision:** minimum Android 7.0 (API 24, Tauri's minimum); target API 36 as Play requires for
  new apps. Native code for arm64-v8a, armeabi-v7a and x86_64.
- **Agreed by:** project owner, 2026-12-17.

## D-027 — Android extras in the first version

- **Decision:** (1) appear in Android's Share menu: a shared `.age` file opens Unlock, other files
  open Lock; (2) print the key backup through Android's print service (also "Save as PDF");
  (3) attach a signed universal APK to GitHub releases for installing without Play.
- **Agreed by:** project owner, 2026-12-17.

## D-028 — Phone navigation

- **Decision:** on small screens the navigation becomes a tab bar (icon + short label). Its
  position, bottom (default) or top, is a preference shown in Settings on Android only.
  Desktop layout is unchanged.
- **Agreed by:** project owner, 2026-12-17.

## D-029 — Android toolchain and build docs

- **Decision:** an Android nix-shell (nixpkgs `androidenv`: SDK 36, build tools, NDK, JDK 17)
  provides the toolchain on Linux/WSL; `~/Android` is left alone. A build guide covers desktop
  and Android builds with nix, and on Windows with Scoop.
- **Agreed by:** project owner, 2026-12-17.

## D-030 — Android testing

- **Decision:** manual testing on the owner's phone over adb (USB or wireless debugging). CI runs
  only tests that need no emulator: Rust cross-builds for the Android targets and JVM unit
  tests for the Kotlin plugin.
- **Agreed by:** project owner, 2026-12-17.

## D-031 — Privacy policy and store listing

- **Decision:** `docs/privacy.md` and `docs/privacy.es.md` (Lockbox collects nothing), linked
  from Play via github.com. Store listing text, graphics, screenshots and the Data safety and
  content-rating answers live in `docs/play/`, in English and Spanish.
- **Agreed by:** project owner, 2026-12-17.

## D-032 — Android auto backup

- **Decision:** Android's automatic backup includes Lockbox's settings and its key file, which
  is always passphrase-protected, so a new or reset phone gets the key back. The app cache
  (temporary copies of files) is excluded.
- **Agreed by:** project owner, 2026-12-17.

## D-033 — Android versionCode

- **Decision:** the Android `versionCode` is a counter unrelated to the version, kept in
  `tauri.android.conf.json` (Gradle reads it) and managed by `scripts/version.mjs`. It starts
  at 1 and goes up by 1 only for a store release: `set X.Y.Z --android-bump` with a new
  version, or `android-bump` alone to upload the same version again. `set` without the flag
  leaves it. `check` fails unless it's a whole number of 1 or more.
- **Why:** Play only needs the code to be higher on each upload and never shows it; versions
  that don't go to Play (desktop-only fixes) shouldn't use one up. This is how the owner
  manages their other apps.
- **Agreed by:** project owner, 2026-12-18.

## D-034 — Sharing keys by QR code

- **Decision:** on desktop and Android, Lockbox shows a QR code for your public key, for any
  saved key, and (D-035) for your private key; the printed backup sheet gets a QR of the secret
  key. Android scans QR codes with the camera. Every platform can read a QR from an image (a
  photo or screenshot). A public key also has Share/Copy as text. A scan recognises the kind
  of key and offers the matching step: save someone's key, or set up your own.
- **Why:** post-quantum public keys are ~2,000 characters, too long to type or read aloud;
  moving a key to a new phone should be a scan.
- **Camera:** the permission is optional (`required="false"`), used only on the device; the
  privacy policy and Play Data safety answers say so.
- **Agreed by:** project owner, 2026-12-18.

## D-035 — Private key transfer code

- **Decision:** the private key QR holds the key encrypted (age passphrase file, armored) with a
  random one-time code that Lockbox shows as text next to the QR, never inside it. The code is
  12 characters from Crockford's base32 in three groups (`K7QM-2XRA-9PTF`, ~60 bits), new every
  time. The receiver scans, types the code, then chooses its own passphrase for that device.
  The sender first proves it's them (D-038 and the Lockbox passphrase).
- **Safety:** the QR hides after 2 minutes; on Android, screenshots and screen recording are
  blocked while it shows; a warning says only to scan it with your own device. The QR is a
  standard age file, so `age -d` with the code also opens it.
- **Why:** a photo of the QR alone is useless, and a weak passphrase isn't exposed to guessing.
- **Agreed by:** project owner, 2026-12-18.

## D-036 — QR encoding

- **Decision:** public keys are written in capitals (QR alphanumeric mode: ~125×125 modules
  instead of ~149 for a post-quantum key), and Lockbox lowercases them when scanning (the age
  CLI rejects capitals). Other payloads are the text as is. No compression: key material is
  random, so it doesn't compress.
- **Agreed by:** project owner, 2026-12-18.

## D-037 — QR libraries

- **Decision:** `qrcode` (Rust, no default features) makes the QR as SVG for every platform.
  Android scans with ZXing core (Apache-2.0) and AndroidX CameraX in our own plugin, and reads
  images with ZXing too. Desktop reads images by letting the WebView decode the picture and
  `rqrr` (pure Rust) find the QR, so no image-decoding crates are added. Everything runs on the
  device; no online service is used.
- **Rejected:** Google ML Kit (via the official Tauri barcode plugin): offline but closed-source
  and larger. A JavaScript decoder in the WebView: slower, and needs camera plumbing.
- **Agreed by:** project owner, 2026-12-18.

## D-038 — OS authentication

- **Decision:** before showing the private key QR or the backup sheet, saving a protected key
  copy, or changing the passphrase, Lockbox asks the operating system to confirm it's the
  device's owner, **in addition** to the Lockbox passphrase (which still decrypts the key):
  Android: fingerprint, face or screen lock (AndroidX Biometric); Windows: Windows Hello;
  macOS: Touch ID or the account password (LocalAuthentication); Linux: polkit asking for the
  user's own password, with a rule the `.deb` and `.rpm` install (the AppImage can't, so there
  only the passphrase is asked).
- **No screen lock set up:** the passphrase alone is accepted, with a note that setting one up
  adds protection.
- **Not now:** unlocking the key with a fingerprint instead of the passphrase (a copy in the OS
  key store) would be a separate feature.
- **Agreed by:** project owner, 2026-12-18.

## D-039 — No internet permission on Android

- **Decision:** the `INTERNET` permission moves from the main Android manifest to the debug one.
  Release builds (Play, GitHub) can't use the network, and the store page and the phone's app
  info show it. Debug builds keep it because `tauri android dev` loads the UI from the PC.
- **Why:** Lockbox never uses the network; the system then enforces what the privacy policy
  promises.
- **Agreed by:** project owner, 2026-12-18.

## D-040 — Play listing

- **Decision:** the Play title is **Lockbox Encrypt** in every language (the name inside the app
  stays Lockbox). Screenshots come in an English and a Spanish set, in the light theme, taken
  with test keys and sample files only.
- **Why:** plain "Lockbox" is shared by many apps; a short suffix helps people find it.
- **Agreed by:** project owner, 2026-12-18.

## D-041 — Play target audience

- **Decision:** in Play Console's target audience form, Lockbox is for **13 and over** (13–15,
  16–17, 18 and over). The content rating stays Everyone, so anyone can install it.
- **Why:** Lockbox is made for families keeping documents, and it never has tracking, ads or
  telemetry, nor cares who the user is or their age. Leaving out the under-13 groups avoids
  the Families policy review without limiting who can install it.
- **Agreed by:** project owner, 2026-12-18.

## D-042 — System bars on Android

- **Decision:** `MainActivity` reads the system bar and cutout sizes from Android and passes them
  to the page (`LockboxBars.get()` at start, pushed again on every change). The CSS uses the
  larger of those and `env(safe-area-inset-*)`. Lockbox does not hide the system buttons
  (no immersive mode).
- **Why:** on some phones (seen on a Huawei Mate X7) the WebView reports the insets as 0, so the
  system buttons covered the tab bar. Hiding them would free space but put Back one swipe away,
  which confuses the people Lockbox is made for.
- **Agreed by:** project owner, 2026-12-18.

## D-043 — Release file names

- **Decision:** every installer in a release is named `Lockbox_<version>_<platform>.<ext>`, with
  the platform as in the build matrix: `windows-x64`, `linux-x64`, `macos-universal`, `android`
  (e.g. `Lockbox_1.0.3_windows-x64.msi`). The CLI archives keep
  `lockbox-cli-<version>-<platform>`. The workflow deletes Tauri's bundle folder before building,
  so installers left in the cached `target/` by earlier versions are never attached again.
- **Why:** Tauri's names don't say the platform (`Lockbox_1.0.2_x64_en-US.msi`, `…_universal.dmg`),
  and the 1.0.1 and 1.0.2 releases carried stale installers from the build cache.
- **Agreed by:** project owner, 2026-12-18.
