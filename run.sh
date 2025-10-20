#!/usr/bin/env bash

# VimSheet - Script de execução conveniente
# Uso: ./run.sh [comando] [args]

set -e

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$PROJECT_DIR"

show_help() {
    cat << EOF
VimSheet - Script de Execução

Uso: ./run.sh [comando] [args]

Comandos disponíveis:
  setup         Entra no ambiente Nix e baixa dependências
  build         Compila o projeto (modo debug)
  release       Compila versão otimizada
  run [file]    Executa o VimSheet
  check         Verifica erros sem compilar
  fmt           Formata o código
  lint          Executa clippy (linter)
  clean         Remove arquivos compilados
  example       Abre arquivo de exemplo
  help          Mostra esta mensagem

Exemplos:
  ./run.sh setup
  ./run.sh build
  ./run.sh run
  ./run.sh run examples/vendas.csv
  ./run.sh example

Para mais informações, veja:
  - README.md        - Documentação completa
  - QUICKSTART.md    - Guia rápido
  - INSTALL.md       - Instalação
  - DEBUG.md         - Informações de debug

EOF
}

check_nix() {
    if ! command -v nix-shell &> /dev/null; then
        echo "Erro: nix-shell não encontrado"
        echo "Este script foi feito para NixOS"
        exit 1
    fi
}

check_cargo() {
    if ! command -v cargo &> /dev/null; then
        echo "Erro: Rust/Cargo não encontrado"
        echo "Execute: ./run.sh setup"
        exit 1
    fi
}

cmd_setup() {
    echo "Entrando no ambiente Nix..."
    nix-shell --run "echo 'Ambiente Nix configurado!'; cargo --version; rustc --version"
}

cmd_build() {
    check_cargo
    echo "Compilando VimSheet (modo debug)..."
    cargo build
    echo "✓ Compilação concluída!"
    echo "Execute com: ./run.sh run"
}

cmd_release() {
    check_cargo
    echo "Compilando VimSheet (modo release - otimizado)..."
    cargo build --release
    echo "✓ Compilação concluída!"
    echo "Executável: ./target/release/vimsheet"
}

cmd_run() {
    check_cargo

    if [ ! -f "target/debug/vimsheet" ]; then
        echo "Projeto não compilado. Compilando primeiro..."
        cargo build
    fi

    if [ -n "$1" ]; then
        echo "Executando VimSheet com arquivo: $1"
        cargo run -- "$1"
    else
        echo "Executando VimSheet..."
        cargo run
    fi
}

cmd_check() {
    check_cargo
    echo "Verificando código..."
    cargo check
}

cmd_fmt() {
    check_cargo
    echo "Formatando código..."
    cargo fmt
    echo "✓ Código formatado!"
}

cmd_lint() {
    check_cargo
    echo "Executando clippy (linter)..."
    cargo clippy
}

cmd_clean() {
    check_cargo
    echo "Limpando arquivos compilados..."
    cargo clean
    echo "✓ Limpeza concluída!"
}

cmd_example() {
    cmd_run "examples/vendas.csv"
}

# Main
case "${1:-help}" in
    setup)
        check_nix
        cmd_setup
        ;;
    build)
        cmd_build
        ;;
    release)
        cmd_release
        ;;
    run)
        shift
        cmd_run "$@"
        ;;
    check)
        cmd_check
        ;;
    fmt|format)
        cmd_fmt
        ;;
    lint|clippy)
        cmd_lint
        ;;
    clean)
        cmd_clean
        ;;
    example)
        cmd_example
        ;;
    help|--help|-h)
        show_help
        ;;
    *)
        echo "Comando desconhecido: $1"
        echo "Use './run.sh help' para ver comandos disponíveis"
        exit 1
        ;;
esac
