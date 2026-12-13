{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  nativeBuildInputs = with pkgs; [
    cargo
    clippy
    rust-analyzer
    rustc
    rustup
    rustfmt
    pkg-config
  ];
  buildInputs = with pkgs; [
    alsa-lib
  ];

  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [ alsa-lib ]);

  shellHook = ''
    echo "Rust development environment loaded"
    rustc --version
  '';
}
