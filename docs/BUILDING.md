# Building Lockbox

How to build the desktop app, the CLI and C library, and the Android app (D-029). Linux and WSL use
Nix; Windows uses [Scoop](https://scoop.sh).

| Output | Built with | Where |
|---|---|---|
| Desktop app | `npx tauri build` | Linux: AppImage, .deb, .rpm · Windows: MSI · macOS: .dmg |
| CLI, C library | `cargo build --release -p lockbox-cli -p lockbox-ffi` | `target/release/` |
| Android app | `npx tauri android build` | `.apk` / `.aab` under `app/src-tauri/gen/android/app/build/outputs/` |

Rust always comes from [rustup](https://rustup.rs); the version is set by `rust-version` in the root
`Cargo.toml`.

## Linux and WSL (Nix)

### Desktop, CLI and tests

`shell.nix` provides Node.js, the WebKitGTK/GTK libraries, `cbindgen`, and the `age` and `tar`
tools used by the interop tests.

```sh
nix-shell
cd app && npm ci            # dev tools only: typescript 7, @tauri-apps/cli, marked
npx tauri dev               # run the app
npx tauri build             # AppImage, .deb and .rpm
cd .. && scripts/check.sh   # every test
```

On WSL the window opens through WSLg. If it stays blank, set
`WEBKIT_DISABLE_DMABUF_RENDERER=1`.

### Android

`shell-android.nix` adds the Android SDK (platform 36, build tools 36.0.0), the NDK and JDK 17 to
everything in `shell.nix`. The first run downloads a few GB into the Nix store; `~/Android` and any
existing SDK are left alone.

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android   # once
nix-shell shell-android.nix
cd app && npm ci
```

Then see [Android commands](#android-commands).

## Windows (Scoop)

These steps follow Tauri's and Android's documented requirements; the project is developed on
Linux, so report anything that doesn't work as written.

### Desktop, CLI and tests

1. Install the **Microsoft C++ Build Tools** (Rust's MSVC toolchain needs them; Scoop doesn't
   package them):
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
   WebView2 is already part of Windows 10 and 11.
2. Install the tools:
   ```powershell
   scoop install git rustup nodejs-lts
   scoop bucket add extras
   scoop install age            # only for the interop tests
   rustup default stable-msvc
   ```
   Windows already includes `tar.exe`. `cbindgen` is only needed to regenerate the C header:
   `cargo install cbindgen`.
3. Build:
   ```powershell
   cd app; npm ci
   npx tauri dev                # run the app
   npx tauri build              # MSI (Tauri downloads the WiX Toolset the first time)
   ```
   Run the full test script from Git Bash (installed with `git`): `bash scripts/check.sh`.

### Android

1. Turn on **Developer Mode** (Settings → System → For developers). Tauri links the built
   libraries into the Android project with symlinks, which Windows only allows in Developer
   Mode.
2. Install JDK 17 and Android's command-line tools (this sets `ANDROID_HOME`):
   ```powershell
   scoop bucket add java
   scoop install temurin17-jdk android-clt
   ```
3. Install the SDK parts and accept the licences:
   ```powershell
   sdkmanager --licenses
   sdkmanager "platform-tools" "platforms;android-36" "build-tools;36.0.0" "ndk;29.0.14206865"
   ```
4. Point Tauri at the NDK and add the Rust targets:
   ```powershell
   [Environment]::SetEnvironmentVariable("NDK_HOME", "$env:ANDROID_HOME\ndk\29.0.14206865", "User")
   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
   ```
   Open a new terminal so `NDK_HOME` is set.

## Android commands

Run these in `app/`, inside `nix-shell shell-android.nix` (Linux) or a terminal set up as above
(Windows).

```sh
# Debug APK for a 64-bit phone (fastest build), install it and start it:
npx tauri android build --debug --apk --target aarch64
adb install -r src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk
adb shell am start -n io.github.dansm5.lockbox.debug/io.github.dansm5.lockbox.MainActivity

# All three CPU types (what releases ship):
npx tauri android build --apk --aab --target aarch64 armv7 x86_64
```

Release builds are signed in CI with the upload key ([ANDROID.md §5](ANDROID.md#5-versions-and-signing)).
To sign a local release build, set these before building (a release build without them is
unsigned and won't install):

```sh
export ANDROID_KEYSTORE_FILE=/path/to/lockbox-upload.jks
export ANDROID_KEYSTORE_PASSWORD=… ANDROID_KEY_ALIAS=upload ANDROID_KEY_PASSWORD=…
```

Debug builds are a separate app, `io.github.dansm5.lockbox.debug` ("Lockbox (debug)"), with
their own key and settings, so they install next to the release app without touching it.

To connect a phone with `adb` (USB or Wi-Fi), see [ANDROID.md §11](ANDROID.md#11-setting-up-the-phone-for-testing).

The Android project lives in `app/src-tauri/gen/android/` and is committed. Tauri rewrites only the
files that its `.gitignore` lists (and the marked block in `AndroidManifest.xml`); don't rerun
`tauri android init`, which would overwrite our changes.
