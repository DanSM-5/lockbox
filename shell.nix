# Development environment: `nix-shell` at the repository root.
# Rust comes from the user's rustup toolchain; everything else is pinned by nixpkgs.
{ pkgs ? import <nixpkgs> { } }:

pkgs.mkShell {
  nativeBuildInputs = with pkgs; [
    pkg-config
    gcc
    nodejs_22
    rust-cbindgen
    # CLI tools used by the interoperability tests
    age
    gnutar
    gzip
    xz
    zstd
    bzip2
  ];

  # Linux system libraries Tauri links against (WebKitGTK webview, GTK dialogs)
  buildInputs = with pkgs; [
    webkitgtk_4_1
    gtk3
    libsoup_3
    glib
    cairo
    pango
    gdk-pixbuf
    atk
    librsvg
    openssl
  ];

  shellHook = ''
    # The npm-installed Tauri CLI is a prebuilt native module that links liblzma
    export LD_LIBRARY_PATH=${pkgs.lib.makeLibraryPath [ pkgs.xz ]}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
    # GTK file dialogs need the GSettings schemas at runtime
    export XDG_DATA_DIRS=${pkgs.gsettings-desktop-schemas}/share/gsettings-schemas/${pkgs.gsettings-desktop-schemas.name}:${pkgs.gtk3}/share/gsettings-schemas/${pkgs.gtk3.name}:$XDG_DATA_DIRS
  '';
}
