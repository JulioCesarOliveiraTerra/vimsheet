#!/usr/bin/env bash
# Script para testar compilação automaticamente

set -e

cd "$(dirname "$0")"

echo "╔════════════════════════════════════════╗"
echo "║  VimSheet - Teste de Compilação       ║"
echo "╚════════════════════════════════════════╝"
echo ""

if ! command -v nix-shell &> /dev/null; then
    echo "❌ nix-shell não encontrado!"
    echo "Este script foi projetado para NixOS"
    exit 1
fi

echo "🔍 Testando compilação com cargo check..."
echo ""

nix-shell --run "
    set -e

    echo '━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━'
    echo '  Fase 1: Verificação de Sintaxe'
    echo '━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━'
    cargo check 2>&1

    CHECK_EXIT=\$?

    echo ''
    echo '━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━'
    echo '  Fase 2: Lint com Clippy'
    echo '━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━'
    cargo clippy --all-targets 2>&1 || true

    echo ''

    if [ \$CHECK_EXIT -eq 0 ]; then
        echo '╔════════════════════════════════════════╗'
        echo '║  ✅ SUCESSO! Código compila!           ║'
        echo '╚════════════════════════════════════════╝'
        echo ''
        echo '📦 Próximos passos:'
        echo '   nix-shell'
        echo '   cargo build --release'
        echo '   ./target/release/vimsheet'
        exit 0
    else
        echo '╔════════════════════════════════════════╗'
        echo '║  ❌ ERRO! Falha na compilação          ║'
        echo '╚════════════════════════════════════════╝'
        exit 1
    fi
"
