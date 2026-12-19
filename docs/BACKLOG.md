# Backlog

Work we know we want but haven't started. Each item says what it needs and what to decide
first; decisions go to [DECISIONS.md](DECISIONS.md) when work starts.

## MSIX and MSIX bundle for Windows

Ship `.msix` (x64) and an `.msixbundle` (x64 + arm64) next to the MSI.

- **Building:** Tauri 2 can't make MSIX (the maintainers plan it for v3,
  [tauri#4818](https://github.com/tauri-apps/tauri/issues/4818)). Options: Microsoft's `winapp`
  CLI, which has a [Tauri guide](https://learn.microsoft.com/en-us/windows/apps/dev-tools/winapp-cli/guides/tauri)
  and bundles x64 + arm64, or `makeappx` from the Windows SDK with our own `AppxManifest.xml`, run
  in the release workflow after `tauri build`.
- **Arm64:** a bundle needs an `aarch64-pc-windows-msvc` build of the app as well.
- **Full trust:** the app runs as a full-trust desktop app (`runFullTrust` capability), as it does
  from the MSI.
- **Certificate:** sign with our own certificate and publish it with the release. Whoever installs
  the MSIX adds the certificate to their trusted store first, as is usual for development builds.
  No paid code-signing certificate or Store listing is needed.
- **Manifest:** declare the `.age` file association again (the MSI's comes from `tauri.conf.json`)
  and the app's icons in the sizes MSIX asks for.
- **Storage:** a packaged app's writes to AppData go to a private per-package folder that Windows
  **deletes on uninstall**, keys folder included. That is the installing person's choice; say so
  clearly in the release notes and the manual, next to the reminder to keep a backup.
- **WebView2:** an MSIX can't run the WebView2 installer. Windows 11 has it built in; on Windows 10
  it must already be installed.
- **Docs:** README download table, manual, RELEASING.md and the release notes.

## OpenPGP (GPG) support

Lock and unlock with OpenPGP keys, writing `name.tar.gz.gpg` (or `.asc`) that stock `gpg -d`
opens. Phase 6 in [DESIGN §11](DESIGN.md#11-phases); the plan in DESIGN §5 picks the pure-Rust
[`pgp`](https://crates.io/crates/pgp) crate (rpgp, MIT/Apache): no GnuPG install needed, and no
Sequoia (LGPL, Nettle build on Windows).

### Decide first

- **Key and message format:** GnuPG doesn't implement RFC 9580's v6 keys or its AEAD messages
  (SEIPD v2). For files that `gpg` opens, generate **v4 keys (Ed25519 + Curve25519)** and write
  **SEIPD v1** messages. Still read what we can of the rest.
- **No post-quantum:** OpenPGP's post-quantum keys (ML-KEM) aren't something `gpg` can use with
  rpgp yet, so OpenPGP files lose the post-quantum protection age files have by default. Say so
  in the UI and the manual.
- **Choosing the protocol:** one file uses one protocol, so age and OpenPGP keys can't be mixed in
  one file. Either a setting (age by default) or the protocol follows the keys picked. The
  **family recovery key** must then exist for each protocol in use.
- **Which keys to accept on import:** Ed25519/Curve25519 only, or RSA as well (common in old
  keyrings, large QR codes). Expired and revoked keys: refuse or warn.
- **Secret key protection:** OpenPGP's own passphrase protection (S2K), so the exported `.asc`
  goes straight into `gpg --import`, rather than Lockbox's `identity.age` wrapper.
- **User ID:** OpenPGP keys carry a name and usually an email. Ask for a name only and make the
  email optional, so nothing personal is required.
- **GnuPG keyring:** reading an installed `gpg` keyring or agent stays out; maybe later.

### Work

- **Dependency:** `pgp` brings many RustCrypto crates (RSA, curves, AES, CAST5, SHA-1, …). Check
  each one against the policy, add them to [DEPENDENCIES.md](DEPENDENCIES.md) and
  `scripts/check-deps.mjs`, and check the size cost on Android.
- **Core:** an `openpgp` adapter behind the `Cipher` trait (`Protocol::OpenPgp`):
  - sniff binary packets and `-----BEGIN PGP MESSAGE-----`;
  - tell a public-key message (PKESK) from a passphrase one (SKESK, like `gpg -c`);
  - stream both ways in constant memory (safety rule 1); check that rpgp's streaming API does this
    for large files;
  - armor gives `.asc`.
- **Keys:** generate, import (`.asc`, binary and pasted text), export public and secret,
  fingerprints, expiry, and saved keys tagged by protocol (`keys.rs`, settings format with a
  migration).
- **QR sharing:** classify scanned OpenPGP public keys (an Ed25519 key is about 1 KB armored,
  fine for a QR code). Reuse the one-time transfer code to carry an OpenPGP secret key.
- **App:** a protocol choice on Lock (or derived from the keys), OpenPGP keys on the Keys screen,
  and the backup sheet for an OpenPGP secret key with `gpg --import` / `gpg -d` recovery steps.
- **CLI and C library:** a protocol flag in the CLI, the protocol enum in the C ABI, and the
  header regenerated.
- **Tests:** round trips, hostile inputs, and interop with real `gpg` in both directions (in the
  Nix shell and CI, like the `age` interop tests): `gpg -d` opens what Lockbox writes, and Lockbox
  opens what `gpg -e` and `gpg -c` write.
- **Docs:** manual (both languages), DESIGN §4 and §5, the README.
