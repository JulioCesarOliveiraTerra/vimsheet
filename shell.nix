{ pkgs ? import <nixpkgs> {} }:

pkgs.mkShell {
  buildInputs = with pkgs; [
    # Rust toolchain
    rustc
    cargo
    rustfmt
    clippy

    # Build dependencies
    pkg-config
    openssl
  ];

  shellHook = ''
    echo "VimSheet development environment"
    echo "Rust version: $(rustc --version)"
    echo "Cargo version: $(cargo --version)"
    echo ""
    echo "Comandos disponíveis:"
    echo "  cargo build          - Compilar o projeto"
    echo "  cargo run            - Executar o projeto"
    echo "  cargo test           - Executar testes"
    echo "  cargo build --release - Compilar versão otimizada"
  '';
}
