# Guia Rápido - VimSheet

## Instalação (NixOS)

```bash
cd ~/repos/vimsheet
nix-shell
cargo build --release
```

## Primeiro Uso

### 1. Iniciar VimSheet

```bash
# Nova planilha vazia
cargo run

# Ou abrir exemplo
cargo run examples/vendas.csv
```

### 2. Navegação Básica

Você começa no **Modo Normal** (barra verde "NORMAL"):

- `h` `j` `k` `l` - Navegar pelas células (esquerda, baixo, cima, direita)
- `gg` - Ir para o início
- `G` - Ir para o fim

### 3. Editar Células

1. Pressione `i` para entrar no **Modo Insert** (barra azul "INSERT")
2. Digite o conteúdo da célula
3. Pressione `Enter` para salvar e ir para próxima linha
4. Ou pressione `Esc` para voltar ao Modo Normal

### 4. Criar uma Tabela Simples

```
1. Pressione 'i' e digite "Nome"
2. Pressione Tab ou 'l' para próxima coluna
3. Pressione 'i' e digite "Idade"
4. Pressione 'j' para descer
5. Continue preenchendo...
```

### 5. Usar Fórmulas

No Modo Insert, digite fórmulas começando com `=`:

```
=SUM(A1:A10)    # Soma valores
=AVG(B1:B5)     # Média
=A1*B1          # Multiplicação
=MAX(C1:C20)    # Máximo
```

### 6. Copiar e Colar

No Modo Normal:

```
yy    # Copiar linha atual
p     # Colar
```

### 7. Deletar

```
x     # Limpar célula atual
dd    # Deletar linha inteira
```

### 8. Modo Visual (Selecionar)

```
v     # Entrar no Modo Visual
hjkl  # Expandir seleção
y     # Copiar seleção
d     # Deletar seleção
Esc   # Sair do Modo Visual
```

### 9. Salvar Arquivo

Pressione `:` para entrar no **Modo Command** e digite:

```
:w planilha.json     # Salvar como JSON
:wq                  # Salvar e sair
:csv planilha.csv    # Exportar para CSV
```

### 10. Comandos Úteis

```
:addrow      # Adicionar linha
:addcol      # Adicionar coluna
:delrow      # Deletar linha atual
:help        # Ver ajuda completa
:q           # Sair
```

## Exemplo Prático: Controle de Gastos

### Passo 1: Criar Cabeçalhos

```
1. Inicie: cargo run
2. Pressione 'i' e digite "Item"
3. Pressione 'Esc', depois 'l' (move direita)
4. Pressione 'i' e digite "Valor"
5. Pressione 'Esc', depois 'l'
6. Pressione 'i' e digite "Total"
```

### Passo 2: Adicionar Dados

```
7. Pressione 'Esc', depois 'j' (desce) e 'h' 'h' (volta para primeira coluna)
8. Pressione 'i' e digite "Almoço"
9. Pressione 'Esc', depois 'l'
10. Pressione 'i' e digite "35.50"
11. Continue adicionando itens...
```

### Passo 3: Calcular Total

```
12. Vá para célula C2 (coluna Total, linha 2)
13. Pressione 'i' e digite "=B2"
14. Para última linha, calcule soma: "=SUM(B2:B10)"
```

### Passo 4: Salvar

```
15. Pressione 'Esc' depois ':'
16. Digite "w gastos.json"
17. Pressione Enter
```

## Atalhos Importantes

| Atalho | Ação |
|--------|------|
| `i` | Editar célula |
| `Esc` | Voltar ao Normal |
| `:w` | Salvar |
| `:q` | Sair |
| `u` | Desfazer |
| `hjkl` | Navegar |
| `yy` | Copiar linha |
| `p` | Colar |
| `dd` | Deletar linha |
| `Ctrl+c` | Sair (emergência) |

## Fórmulas Comuns

```
=SUM(A1:A10)        # Soma
=AVG(A1:A10)        # Média
=COUNT(A1:A10)      # Contar
=MAX(A1:A10)        # Máximo
=MIN(A1:A10)        # Mínimo
=A1+B1              # Adicionar células
=A1*B1              # Multiplicar
=A1/B1              # Dividir
```

## Dicas

1. **Sempre comece no Modo Normal** - Use `Esc` para voltar
2. **Use `:help`** - Ver todos os comandos disponíveis
3. **Salve frequentemente** - Use `:w` regularmente
4. **Fórmulas recalculam automaticamente** - Ao editar células referenciadas
5. **Use `u` para desfazer** - Não tenha medo de experimentar

## Próximos Passos

- Leia o README.md para documentação completa
- Experimente o arquivo de exemplo: `cargo run examples/vendas.csv`
- Explore modo Visual para selecionar ranges
- Teste diferentes fórmulas

## Sair do VimSheet

```
:q              # Sair
:wq             # Salvar e sair
Ctrl+c          # Sair imediatamente (sem salvar)
```

---

Divirta-se usando o VimSheet!
