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

## OpenPGP support

Lock and unlock with OpenPGP keys, writing files that any tool following the OpenPGP standard
(RFC 9580) opens. Phase 6 in [DESIGN §11](DESIGN.md#11-phases). The plan in DESIGN §5 picks the
pure-Rust [`pgp`](https://crates.io/crates/pgp) crate (rpgp, MIT/Apache): no GnuPG install needed,
and no Sequoia library (LGPL, Nettle build on Windows).

### Agreed (2026-12-18, record as decisions when work starts)

- **The standard is the only target: OpenPGP, RFC 9580.** v6 keys (Ed25519 signing, X25519
  encryption) and SEIPD v2 (authenticated encryption) messages. GnuPG compatibility isn't a goal:
  GnuPG follows its own fork (LibrePGP) and doesn't read v6 keys or SEIPD v2. Tools that do
  include Sequoia (`sq`), rpgp, OpenPGP.js and GopenPGP. The backup sheet and manual give
  `sq decrypt` / `sq key import` recovery commands, not `gpg`.
- **Only the newest, strongest key types.** Import v6 keys only; no RSA, no v4 keys.
- **A setting chooses the protocol** (age by default) for the whole app. Keys are independent per
  protocol and never mixed: an OpenPGP file has OpenPGP keys only. The family recovery key needs
  its own OpenPGP key.
- **Secret keys use OpenPGP's own passphrase protection** (S2K, Argon2 in RFC 9580), so an exported
  secret key imports straight into other OpenPGP tools.
- **User ID:** ask for a name; the email is optional, so nothing personal is required.
- **No GnuPG or other keyring integration**, at least at first.

### Still to decide

- **Post-quantum:** the IETF OpenPGP post-quantum design (ML-KEM-768 + X25519 on v6 keys) is
  implemented in rpgp. GnuPG's Kyber support uses an incompatible LibrePGP format, which doesn't
  matter given the target above. Decide whether rpgp's support is stable enough, and whether it
  is the default for new keys, as age's post-quantum keys are.
- **Expired and revoked keys:** refuse them (fits "strongest only") or warn.
- **Extension:** `.pgp` (neutral, and doesn't suggest `gpg` opens it) or `.gpg`; armored files are
  `.asc`.

### Steps

1. **Decisions:** record the above in DECISIONS.md and settle the open points.
2. **Dependency:** `pgp` brings many RustCrypto crates. Keep only what v6 + X25519/Ed25519 (+ ML-KEM)
   need if its features allow; check each against the policy, add them to
   [DEPENDENCIES.md](DEPENDENCIES.md) and `scripts/check-deps.mjs`, and check the size cost on
   Android.
3. **Core cipher:** an `openpgp` adapter behind the `Cipher` trait (`Protocol::OpenPgp`):
   - sniff binary packets and `-----BEGIN PGP MESSAGE-----`;
   - tell a public-key message (PKESK) from a passphrase one (SKESK);
   - stream both ways in constant memory (safety rule 1); check that rpgp's streaming API does this
     for large files;
   - armor gives `.asc`.
4. **Core keys:** generate, import (`.asc`, binary and pasted text, v6 only), export public and
   secret, fingerprints, expiry and revocation; saved keys tagged by protocol (`keys.rs`, settings
   format with a migration).
5. **QR sharing:** classify scanned OpenPGP public keys (a v6 X25519 key is well under the QR
   limit; a post-quantum one is far larger, like age's). Reuse the one-time transfer code to carry
   an OpenPGP secret key.
6. **App:** the protocol setting; OpenPGP keys on the Keys screen, including a separate recovery
   key; Lock and Unlock for `.pgp`/`.asc`; the backup sheet with `sq` recovery steps; the OS check
   before revealing a secret key, as for age.
7. **CLI and C library:** a protocol flag in the CLI, the protocol enum in the C ABI, and the
   header regenerated.
8. **Tests:** round trips, hostile inputs, and interop with Sequoia's `sq` in both directions (in
   the Nix shell and CI, like the `age` interop tests): `sq decrypt` opens what Lockbox writes, and
   Lockbox opens what `sq encrypt` writes, with a key and with a passphrase.
9. **Docs:** manual (both languages), DESIGN §4 and §5, README, privacy policy unchanged (still
   nothing leaves the device).
