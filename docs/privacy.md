# Lockbox privacy policy

*Last updated: 18 December 2026* · [Español](privacy.es.md)

Lockbox locks (encrypts) and unlocks files on your device. It is made for families who want to
keep documents safe, and it is open source: <https://github.com/DanSM-5/lockbox>.

## What Lockbox collects

**Nothing.** Lockbox has no accounts, no analytics, no advertising and no crash reporting. It
doesn't send anything to its developer or to anyone else.

## The network

Lockbox never uses the internet. On Android it doesn't even have permission to: the phone
blocks any network access, and the app's page in Settings and on Google Play shows this.

## Your files and keys

- Files you lock or unlock stay on your device, in the places you choose. Lockbox doesn't keep
  copies; temporary copies made while it works are deleted when it finishes.
- Your secret key is stored on your device, encrypted with your passphrase. Lockbox can't
  recover a forgotten passphrase.
- Public keys you save and your settings (language, theme) are stored on your device.

## Android backup

Android can back up apps' data to your Google account and restore it on a new phone. Lockbox
allows this for its key and settings, so a new phone gets your key back. Your key is still
encrypted with your passphrase in that backup, so the backup alone can't open your files. You
can turn backups off in Android's settings. This backup is run by Google, under Google's
privacy policy.

## Camera

On Android, Lockbox uses the camera only while you scan a key's QR code, and only if you allow
it. The pictures are read on your device and never saved or sent anywhere.

## Fingerprint and screen lock

Before showing or changing your secret key, Lockbox asks your device to confirm it's you
(fingerprint, face, screen lock, Windows Hello or Touch ID). Your device does the check;
Lockbox only learns whether it succeeded, never your fingerprint, face or PIN.

## Sharing

When you use Share or print, the file or text goes to the app or printer you choose, and
that app's own privacy policy applies.

## Children

Lockbox collects no data from anyone, including children.

## Changes

If this policy changes, the new version will be published at this address, with a new date.

## Contact

Questions: open an issue at <https://github.com/DanSM-5/lockbox/issues>, or use the contact
email on Lockbox's Google Play page.
