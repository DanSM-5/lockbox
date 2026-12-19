# Releasing Lockbox

The version lives in one place: `[workspace.package] version` in the root `Cargo.toml`.

```sh
node scripts/version.mjs               # current version
node scripts/version.mjs set 1.1.0     # bump everywhere + new CHANGELOG.md section
                                       # (add --android-bump for a Google Play release)
node scripts/version.mjs check         # fail if any version field disagrees
node scripts/version.mjs android-bump  # Android versionCode + 1 only (re-upload to Play)
```

To release:

1. Review `CHANGELOG.md` and commit.
2. Tag: `git tag -a v1.1.0 -m "Lockbox 1.1.0"`, then push the branch and the tag.
3. Run **Actions → Release** on the tag with *publish* ticked.

That creates a draft GitHub release with the Windows MSI, the Linux AppImage, .deb and .rpm, the
macOS dmg, the Android APK and AAB (signed with the Play upload key) and the CLI + C library
archives, all named `Lockbox_<version>_<platform>.<ext>` (D-043). Review it and publish it by
hand. The workflow can also build any branch or commit without publishing.

The AAB goes to Google Play by hand; see [ANDROID.md §6](ANDROID.md#6-release-workflow).
Details: [DESIGN §10.1](DESIGN.md#101-versions-and-releases-d-016-to-d-019).
