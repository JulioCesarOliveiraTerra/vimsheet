# Guia de Instalação - VimSheet

## NixOS / Nix

### Opção 1: Usando nix-shell (Recomendado)

O projeto inclui um arquivo `shell.nix` que configura automaticamente o ambiente de desenvolvimento:

```bash
cd ~/repos/vimsheet
nix-shell

# Dentro do nix-shell, compile o projeto:
cargo build --release

# Execute:
./target/release/vimsheet
```

### Opção 2: Instalação permanente do Rust

Se preferir instalar o Rust permanentemente no seu sistema NixOS, adicione ao seu `configuration.nix`:

```nix
environment.systemPackages = with pkgs; [
  rustc
  cargo
  rustfmt
  clippy
];
```

Depois reconstrua o sistema:

```bash
sudo nixos-rebuild switch
```

### Opção 3: Home Manager

Se você usa Home Manager, adicione ao seu `home.nix`:

```nix
home.packages = with pkgs; [
  rustc
  cargo
];
```

Depois aplique as mudanças:

```bash
home-manager switch
```

### Opção 4: Usando rustup (não recomendado no NixOS)

```bash
# Instalar rustup
nix-env -iA nixpkgs.rustup

# Instalar toolchain estável
rustup default stable
```

## Linux (outras distribuições)

### Ubuntu/Debian

```bash
# Instalar Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Recarregar ambiente
source $HOME/.cargo/env

# Compilar VimSheet
cd ~/repos/vimsheet
cargo build --release
```

### Arch Linux

```bash
# Instalar Rust
sudo pacman -S rust cargo

# Compilar VimSheet
cd ~/repos/vimsheet
cargo build --release
```

### Fedora

```bash
# Instalar Rust
sudo dnf install rust cargo

# Compilar VimSheet
cd ~/repos/vimsheet
cargo build --release
```

## MacOS

```bash
# Instalar Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Compilar VimSheet
cd ~/repos/vimsheet
cargo build --release
```

## Verificar Instalação

Após a instalação do Rust, verifique:

```bash
rustc --version
cargo --version
```

## Compilar e Executar

```bash
# Entrar no diretório
cd ~/repos/vimsheet

# Compilar versão de desenvolvimento (mais rápido)
cargo build

# Executar versão de desenvolvimento
cargo run

# Compilar versão otimizada (recomendado para uso)
cargo build --release

# Executar versão otimizada
./target/release/vimsheet

# Ou adicionar ao PATH
sudo cp target/release/vimsheet /usr/local/bin/
vimsheet
```

## Problemas Comuns

### "cargo: command not found"

Rust não está instalado ou não está no PATH. Siga as instruções de instalação acima.

### Erro de compilação no NixOS

Use `nix-shell` para entrar no ambiente de desenvolvimento correto:

```bash
cd ~/repos/vimsheet
nix-shell
cargo build
```

### Dependências faltando

O projeto usa apenas dependências Rust que são instaladas automaticamente pelo Cargo. Não são necessárias dependências de sistema além do Rust.

## Atualizar Dependências

```bash
cd ~/repos/vimsheet
cargo update
cargo build --release
```

## Desenvolvimento

Para contribuir com o projeto:

```bash
# Formatar código
cargo fmt

# Verificar erros
cargo check

# Lint
cargo clippy

# Testes
cargo test

# Executar em modo de desenvolvimento
cargo run
```

## Suporte

Se encontrar problemas, verifique:

1. Versão do Rust: `rustc --version` (requer 1.70+)
2. Versão do Cargo: `cargo --version`
3. Logs de erro: `cargo build 2>&1 | tee build.log`

Para mais ajuda, consulte o README.md ou abra uma issue no repositório.
