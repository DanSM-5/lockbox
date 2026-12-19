# Lockbox

A small app that puts files and folders into **one encrypted file** and gets them back, built so
non-technical people can use it safely. Every file it writes also opens with the standard
command-line tools:

```sh
age -d -i key.txt Photos.tar.gz.age | tar -xzf -
```

- **Encryption:** [age](https://age-encryption.org), with post-quantum keys by default and a
  family recovery key on every file.
- **Compression:** gzip, xz, zstd, bzip2 or none.
- **Platforms:** Windows, Linux (X11 and Wayland) and Android. macOS builds but isn't tested.
- **Languages:** English and Spanish, following the system; light and dark themes.

## Download

- **Android:** [Lockbox Encrypt on Google Play](https://play.google.com/store/apps/details?id=io.github.dansm5.lockbox).
- **Windows, Linux, macOS:** the [latest release](https://github.com/DanSM-5/lockbox/releases/latest).

| System | File | |
|---|---|---|
| Windows 10/11 | `Lockbox_<version>_windows-x64.msi` | Not code-signed yet: Windows may warn, choose *More info → Run anyway*. |
| Linux, any distribution | `Lockbox_<version>_linux-x64.AppImage` | `chmod +x` it, then run it. |
| Debian, Ubuntu, Mint | `Lockbox_<version>_linux-x64.deb` | `sudo apt install ./Lockbox_<version>_linux-x64.deb` |
| Fedora, openSUSE | `Lockbox_<version>_linux-x64.rpm` | `sudo dnf install ./Lockbox_<version>_linux-x64.rpm` |
| macOS | `Lockbox_<version>_macos-universal.dmg` | Not notarized: right-click the app → *Open* the first time. |
| Android without Play | `Lockbox_<version>_android.apk` | Allow installing from your browser or file manager. |
| Command line and C library | `lockbox-cli-<version>-<platform>` | For scripts and other programs. |

Check downloads against `SHA256SUMS.txt` in the release. Releases up to 1.0.2 used Tauri's file
names (`Lockbox_1.0.2_x64_en-US.msi`, `Lockbox_1.0.2_amd64.deb`, …).

How to use it: the [user manual](docs/manual.md) ([español](docs/manual.es.md)), which the app
also shows on its Help screen. Lockbox collects nothing: see the
[privacy policy](docs/privacy.md).

## Develop

On Linux or WSL with [Nix](https://nixos.org):

```sh
nix-shell
cd app && npm ci          # dev tools only: typescript, @tauri-apps/cli, marked
npx tauri dev             # run the app
npx tauri build           # AppImage, .deb and .rpm (MSI on Windows)
cd .. && scripts/check.sh # every test and check
```

Windows (Scoop) and Android setup are in [docs/BUILDING.md](docs/BUILDING.md); project layout,
tests and translations in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). Everything else (design,
decisions, releases) is listed in [docs/](docs/README.md).

## License

[MIT](LICENSE.md).
