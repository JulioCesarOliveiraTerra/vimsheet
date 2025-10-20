#!/usr/bin/env bash
# Script de verificação automática

cd "$(dirname "$0")"

echo "=== VimSheet - Verificação Automática ==="
echo ""

if ! command -v nix-shell &> /dev/null; then
    echo "❌ nix-shell não encontrado!"
    exit 1
fi

echo "✓ Encontrado: nix-shell"
echo ""
echo "Entrando no ambiente Nix e verificando código..."
echo ""

nix-shell --run "
    echo '=== Verificando compilação ==='
    cargo check 2>&1

    if [ \$? -eq 0 ]; then
        echo ''
        echo '✓ Código compila sem erros!'
        echo ''
        echo '=== Executando clippy (linter) ==='
        cargo clippy -- -D warnings 2>&1 || true
        echo ''
        echo '=== Resumo ==='
        echo '✓ Verificação concluída!'
        echo 'Para compilar: nix-shell --run \"cargo build --release\"'
        echo 'Para executar: nix-shell --run \"cargo run\"'
    else
        echo ''
        echo '❌ Erro na compilação!'
        exit 1
    fi
"
