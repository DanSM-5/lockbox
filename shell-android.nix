# Android development environment: `nix-shell shell-android.nix` at the repository root.
# Everything from shell.nix, plus the Android SDK, NDK and JDK (D-029).
# Rust still comes from rustup; add the Android targets once with:
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
{ pkgs ? import <nixpkgs> {
    config.allowUnfree = true;
    config.android_sdk.accept_license = true;
  }
}:

let
  platformVersion = "36";
  buildToolsVersion = "36.0.0";
  ndkVersion = "29.0.14206865";

  android = pkgs.androidenv.composeAndroidPackages {
    platformVersions = [ platformVersion ];
    buildToolsVersions = [ buildToolsVersion ];
    includeNDK = true;
    ndkVersions = [ ndkVersion ];
    includeEmulator = false;
    includeSources = false;
    includeSystemImages = false;
  };
  sdk = "${android.androidsdk}/libexec/android-sdk";
in
pkgs.mkShell {
  inputsFrom = [ (import ./shell.nix { inherit pkgs; }) ];
  nativeBuildInputs = [ android.androidsdk pkgs.jdk17 ];

  ANDROID_HOME = sdk;
  ANDROID_SDK_ROOT = sdk;
  NDK_HOME = "${sdk}/ndk/${ndkVersion}";
  JAVA_HOME = pkgs.jdk17.home;
  # Use the SDK's aapt2 rather than the one Gradle downloads (needed on NixOS, harmless elsewhere).
  GRADLE_OPTS = "-Dorg.gradle.project.android.aapt2FromMavenOverride=${sdk}/build-tools/${buildToolsVersion}/aapt2";
}
