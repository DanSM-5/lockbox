# Sharing keys by QR code: plan

Status: steps 1–7 done and tested on two phones (core rules; showing QR codes; reading them from pictures; private key transfer; OS authentication; camera scanner; manual). Step 8: privacy policy, listing text, form answers, graphics and screenshots done; the owner's first Play upload is left. Windows Hello, Touch ID and polkit still need trying on those systems. Step 8 is the Play material deferred from the Android plan.

## 1. Goal

Move keys between devices without typing them:

- **Your public key, or any saved key** (so others can lock files for you): show it as a QR
  code, or share/copy it as text. Desktop and Android.
- **Your private key** (to set up your own new phone or computer): show it as a QR code
  protected by a one-time transfer code. Desktop and Android.
- **Read a QR code**: with the camera (Android), or from a photo or screenshot (every
  platform). Lockbox works out what kind of key it is and offers the right next step.
- **Backup sheet**: the printed page also carries the secret key as a QR code.

Everything runs on the device; no online service is involved (D-037).

## 2. What goes in a QR code

| Content | Length | Written as | QR size (approx.) |
|---|---|---|---|
| Post-quantum public key `age1pq1…` | 1,959 chars | Capitals (alphanumeric mode, D-036) | 125×125, level L |
| Classic public key `age1…` | 62 chars | Capitals | 25×25 |
| SSH public key `ssh-ed25519 …` | ~100 chars | As is | 33×33 |
| Transfer (private key, D-035) | ~500 chars | Armored age file, as is | ~73×73, level M |
| Secret key on the backup sheet | 77 chars | As is (it's on the page as text already) | 33×33, level M |

Public keys use level L (fewest modules); they're shown full-screen, so damage isn't a concern.
The QR is always dark on white with a 4-module quiet zone, also in the dark theme. While a QR
shows on Android, the screen stays on at full brightness.

## 3. Reading a QR code

The decoded text is classified in the core (so desktop, Android and tests share the rules):

| Starts with | Kind | Next step |
|---|---|---|
| `age1pq1`, `age1` (any case), `ssh-` | Someone's public key | Save it: ask for a name and "always include" (existing checks: duplicates, no mixing post-quantum and classic) |
| `-----BEGIN AGE ENCRYPTED FILE-----` | Transfer | Ask for the transfer code, then a new passphrase for this device; confirm before replacing an existing key |
| `AGE-SECRET-KEY-` | Plain secret key (backup sheet) | Ask for a new passphrase; confirm before replacing |
| Your own public key | — | "This is your own key", nothing to save |
| Anything else | — | "This QR code isn't a Lockbox key" |

Transfer codes are typed forgivingly: case, spaces and dashes are ignored, and `O`/`I`/`L` read
as `0`/`1`/`1` (Crockford's base32).

## 4. Screens

- **Keys → Your key**: *Show as QR code* (public), *Share* (Android share sheet) or *Copy*
  (desktop), *Move my key to another device* (private, D-035).
- **Keys → Saved keys**: a QR button on each saved key.
- **Keys → I already have a key / Saved keys → Add**: *Scan a QR code* (Android) and *Read a QR
  code from a picture* (everywhere), next to the paste box and *Choose a key file…*.
- **QR view**: full-screen QR, the key's name, the text (wrapped), Close. The private variant
  adds the transfer code in large type, a 2-minute countdown and the warning; on Android it
  blocks screenshots (`FLAG_SECURE`).
- **Backup sheet**: the QR beside the secret key text, with a line saying what it is.

## 5. OS authentication (D-038)

One backend command, `confirm_owner(reason)`, returning `confirmed`, `notSetUp` or `cancelled`.
It runs before the private key QR, the backup sheet, saving a protected copy, and changing the
passphrase. `notSetUp` continues with the passphrase alone and shows a one-time note.

| Platform | Mechanism | Notes |
|---|---|---|
| Android | AndroidX Biometric 1.1 `BiometricPrompt`, biometric or screen lock | No screen lock → `notSetUp` |
| Windows | Windows Hello, `UserConsentVerifier` (for the app's window) | `windows` crate, already in Tauri's dependency tree; compiled only in CI until tested on Windows |
| macOS | `LAContext` device-owner authentication (Touch ID or password) | `objc2-local-authentication`; compiled only in CI, untested |
| Linux | polkit action `io.github.dansm5.lockbox.confirm-owner` (`auth_self`; polkit IDs are lowercase), checked with `pkcheck` | The `.deb`/`.rpm` install `app/src-tauri/linux/io.github.dansm5.lockbox.policy`; without it (AppImage) or without a polkit agent → `notSetUp` |

## 6. Steps

1. **Core**: classify QR text; seal and open a transfer (age passphrase file); make and
   normalise transfer codes. Unit tests, including `age -d` opening a transfer (interop).
2. **QR display**: `qrcode` → SVG in the app backend; the QR view; public key and saved-key QR;
   Share/Copy as text; backup sheet QR. Round-trip tests (make with `qrcode`, read with `rqrr`)
   for every row of §2 at real sizes.
3. **Reading from a picture**: desktop (WebView decodes the image, `rqrr` finds the QR) and
   Android (ZXing on a bitmap); the classify → next-step flow of §3.
4. **Private key transfer**: the transfer QR view with code, countdown and warning;
   `FLAG_SECURE` and brightness on Android.
5. **OS authentication**: `confirm_owner` on each platform, the polkit action in the Linux
   packages, and the gated actions.
6. **Android camera scanner**: a scan screen in our plugin (CameraX preview + ZXing), the camera
   permission (optional), and its request flow.
7. **Docs**: manual (English and Spanish) for QR sharing and OS authentication,
   `DEPENDENCIES.md`.
8. **Play material** (Android plan step 7, deferred here): privacy policy (English and Spanish,
   including the camera on device only), Play listing, graphics and screenshots, Data safety
   and content rating answers, and the Android section of the manual. Then the owner's first
   Play upload (Android plan step 8).

## 7. New dependencies

| Where | Dependency | Why |
|---|---|---|
| App backend | `qrcode` (no default features) | Make QR codes as SVG |
| App backend (desktop) | `rqrr` | Find and decode a QR in a picture |
| App backend (Windows) | `windows` features `Security_Credentials_UI`, `Win32_System_WinRT` | Windows Hello |
| App backend (macOS) | `objc2-local-authentication` | Touch ID / password |
| Android | `com.google.zxing:core` | Decode QR codes (camera and pictures) |
| Android | `androidx.camera:camera-camera2`, `-lifecycle`, `-view` | Camera preview and frames |
| Android | `androidx.biometric:biometric` | Fingerprint / screen-lock prompt |

Exact versions and the crates they bring in go into `DEPENDENCIES.md` when each is added.

## 8. Testing

- Rust: classification, transfer seal/open, code normalisation, QR round trips, `age -d` interop.
- UI (Node tests): the next step chosen for each kind of scanned text; QR view texts in both
  languages.
- Kotlin (JVM): code paths that don't need a camera (bitmap decoding of generated QR images).
- On the phone: camera scan of a desktop-shown QR (public and transfer), picture import,
  fingerprint and screen-lock prompts, screenshot blocking.
- Windows Hello and polkit by hand on those systems; macOS untested.
