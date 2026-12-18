# Dependencies

Policy (decision [D-010](DECISIONS.md#d-010--dependency-policy)): add a dependency only when
writing it ourselves would be unreasonable; bundle everything into the binary; pin versions with
`Cargo.lock` and `app/package-lock.json`; list every **direct** dependency here.
`node scripts/check-deps.mjs` fails if one is missing from this file, or if the UI gains a
runtime npm dependency.

## Rust crates

| Crate | Used by | Kind | Version | License | Why | How it ships |
|---|---|---|---|---|---|---|
| `age` | core | normal | 0.13 | MIT OR Apache-2.0 | age encryption: post-quantum, X25519, scrypt passphrases, SSH recipients (features `armor`, `ssh`, `legacy`) | Pure Rust, compiled in |
| `tar` | core | normal | 0.4 | MIT OR Apache-2.0 | Writing and reading tar archives | Pure Rust, compiled in |
| `flate2` | core | normal | 1 | MIT OR Apache-2.0 | gzip (`rust_backend` = miniz_oxide) | Pure Rust, compiled in |
| `liblzma` | core | normal | 0.4 | MIT OR Apache-2.0 | xz | Bundled xz C source (0BSD), statically linked (`static` feature) |
| `bzip2` | core | normal | 0.6 | MIT OR Apache-2.0 | bzip2 | Pure Rust (`libbz2-rs-sys`), compiled in |
| `zstd` | core | normal | 0.14 | BSD-3-Clause | zstd | Bundled zstd C source (BSD), statically linked |
| `getrandom` | core | normal | 0.4 | MIT OR Apache-2.0 | Random one-time transfer codes (D-035); already used inside `age`, so it adds no crates | Pure Rust, compiled in; uses the OS random source |
| `tempfile` | core; cli, ffi, app (dev) | normal / dev | 3 | MIT OR Apache-2.0 | Hidden staging folder for safe unlocking; temp dirs in tests | Pure Rust, compiled in |
| `tauri` | app | normal | 2.13 | Apache-2.0 OR MIT | Desktop shell, IPC, windows | Compiled in; uses the OS webview |
| `tauri-plugin-dialog` | app | normal | 2.9 | Apache-2.0 OR MIT | Native open/save/folder dialogs (xdg-desktop-portal / GTK on Linux, Win32 on Windows) | Compiled in |
| `serde` | app | normal | 1 | MIT OR Apache-2.0 | Command arguments/results and settings (already required by Tauri) | Compiled in |
| `serde_json` | app | normal | 1 | MIT OR Apache-2.0 | `settings.json` (already required by Tauri) | Compiled in |
| `qrcode` | app | normal | 0.15 | MIT OR Apache-2.0 | Making QR codes for sharing keys (D-034); `std` only, no image or SVG features, so no dependencies | Pure Rust, compiled in |
| `rqrr` | app (desktop; dev everywhere) | normal / dev | 0.11 | (MIT OR Apache-2.0) AND ISC | Reading QR codes from pictures on desktop (D-037; the WebView decodes the picture) and in tests; no default features (no image crate) | Pure Rust, compiled in (not on Android) |
| `windows` | app (Windows) | normal | 0.62 | MIT OR Apache-2.0 | Windows Hello before revealing the private key (D-038; features `Security_Credentials_UI`, `Win32_System_WinRT`); already used by Tauri | Compiled in; Windows only |
| `windows-future` | app (Windows) | normal | 0.3 | MIT OR Apache-2.0 | Waiting for the Windows Hello result; already used by `windows` | Compiled in; Windows only |
| `objc2` | app (macOS) | normal | 0.6 | MIT | Objective-C calls for Touch ID (D-038); already used by Tauri | Compiled in; macOS only |
| `objc2-foundation` | app (macOS) | normal | 0.3 | MIT | `NSString`/`NSError` for Touch ID; already used by Tauri | Compiled in; macOS only |
| `objc2-local-authentication` | app (macOS) | normal | 0.3 | MIT | Touch ID or the account password (`LAContext`, D-038); the only crate this adds | Compiled in; macOS only; system framework |
| `block2` | app (macOS) | normal | 0.6 | MIT | The reply callback for Touch ID; already used by Tauri | Compiled in; macOS only |
| `tauri-build` | app | build | 2.8 | Apache-2.0 OR MIT | Build script: embeds config, icons and the UI | Build time only |

`lockbox-cli` and `lockbox-ffi` depend only on `lockbox-core` (argument parsing, JSON output and
errors are hand-written to avoid crates such as clap, serde_json and thiserror).

Transitive crate counts (`cargo tree -e normal`, 2026-12-17): core ≈ 170, app ≈ 356. Most of
the core's come from `age` (its crypto primitives, post-quantum ML-KEM, SSH/RSA support and
the i18n system it uses for error messages); most of the app's come from Tauri.

## npm packages (development only)

The UI has **no runtime npm dependencies**: it is compiled by `tsc` and talks to Tauri through
`window.__TAURI__` (D-008). These are only needed to build and test.

| Package | Version | License | Why |
|---|---|---|---|
| `typescript` | 7.0.2 | Apache-2.0 | TypeScript 7 compiler (`tsc`, native) |
| `@tauri-apps/cli` | 2.13.1 | Apache-2.0 OR MIT | `tauri dev` / `tauri build` / `tauri icon` |
| `marked` | 18.4.2 | MIT | Converts `docs/manual.md` to HTML at build time (D-011); no dependencies of its own |

Tests use Node's built-in `node:test`; there is no test framework dependency.

## System components at run time

| Component | Platform | Notes |
|---|---|---|
| WebView2 | Windows | Preinstalled on Windows 10/11; the MSI can bootstrap it otherwise |
| WebKitGTK 4.1, GTK 3 | Linux | System packages for .deb/.rpm; bundled inside the AppImage |
| `xdg-open` / `explorer` | Linux / Windows | "Open folder" and web links in the manual |

## Android (`app/src-tauri/gen/android`)

The Android project comes from Tauri's template (`tauri android init`, D-023). Gradle downloads
these from Google's Maven and Maven Central; versions are pinned in the Gradle files.

| Dependency | Version | License | Why | How it ships |
|---|---|---|---|---|
| Gradle (wrapper) | 9.9.2 | Apache-2.0 | Android build tool | Build time only |
| Android Gradle Plugin | 9.5.2 | Apache-2.0 | Builds the APK/AAB | Build time only |
| Kotlin Gradle plugin | 2.2.10 | Apache-2.0 | Compiles the Kotlin activity and Tauri's Android code | Build time only |
| `androidx.webkit:webkit` | 1.14.0 | Apache-2.0 | WebView helpers used by Tauri | In the APK |
| `androidx.appcompat:appcompat` | 1.7.1 | Apache-2.0 | Base activity (Tauri) | In the APK |
| `androidx.activity:activity-ktx` | 1.10.1 | Apache-2.0 | Edge-to-edge and activity results (Tauri, dialog plugin) | In the APK |
| `com.google.android.material:material` | 1.12.0 | Apache-2.0 | App theme (template) | In the APK |
| `androidx.lifecycle:lifecycle-process` | 2.10.0 | Apache-2.0 | App lifecycle events (Tauri) | In the APK |
| `androidx.biometric:biometric` | 1.1.0 | Apache-2.0 | Fingerprint, face or screen lock before revealing the private key (D-038); 1.4 needs compileSdk 36.1 | In the APK |
| `androidx.camera:camera-camera2`, `camera-lifecycle`, `camera-view` | 1.5.3 | Apache-2.0 | Camera preview and frames for scanning QR codes (D-037); 1.6+ may need a newer compileSdk | In the APK |
| `com.google.zxing:core` | 3.5.4 | Apache-2.0 | Reading QR codes from pictures and the camera (D-037); pure Java, no Google services | In the APK |
| `junit:junit` | 4.13.2 | EPL-1.0 | JVM unit tests | Test only |

Toolchain (`shell-android.nix`, D-029): Android SDK platform 36, build tools 36.0.0, NDK
29.0.14206865, JDK 17, plus the rustup targets `aarch64-linux-android`,
`armv7-linux-androideabi` and `x86_64-linux-android`. The core's C libraries (xz, zstd) are
compiled with the NDK by their existing crates.

## Development tools (`shell.nix`)

Rust toolchain (rustup), Node.js 22, `cbindgen` (C header), `gcc` and `pkg-config`, the
WebKitGTK/GTK development libraries, and `age`, `tar`, `gzip`, `xz`, `zstd`, `bzip2` for the
interoperability tests.

## Continuous integration (`.github/workflows/release.yml`)

Only GitHub's own actions are used, pinned to a major version (all on the Node 24 runtime):

| Action | Why |
|---|---|
| `actions/checkout@v7` | Check out the requested ref |
| `actions/setup-node@v7` | Node.js 22 for the UI build and scripts |
| `actions/cache@v6` | Cache Cargo downloads and build output |
| `actions/upload-artifact@v7` / `download-artifact@v8` | Pass build outputs to the release job |

Other tools used in CI:

| Tool | Where | Notes |
|---|---|---|
| `age` 1.4.0 | Test job | Official release tarball, verified against a pinned SHA-256; needed for the post-quantum interop tests (Ubuntu's package is too old) |
| WebKitGTK/GTK dev packages, `patchelf`, `file` | Linux jobs | From Ubuntu's archive |
| WiX Toolset | Windows build | Downloaded by `tauri build` to make the MSI |
| linuxdeploy | Linux build | Downloaded by `tauri build` to make the AppImage |
| `gh` | Release job | Preinstalled on GitHub runners; creates the draft release |
