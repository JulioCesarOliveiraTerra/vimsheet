# VimSheet

Uma planilha de terminal inspirada no Vim, com comandos modais e interface no terminal.

## Recursos

- **Modos modais** inspirados no Vim (Normal, Insert, Visual, Command)
- **Navegação estilo Vim** (hjkl, gg, G, 0, $, etc)
- **Fórmulas** com suporte a SUM, AVG, COUNT, MAX, MIN e operações aritméticas
- **Undo/Redo** para desfazer alterações
- **Copiar/Colar** linhas e ranges
- **Importar/Exportar** arquivos CSV e JSON
- **Interface colorida** no terminal usando Ratatui
- **✨ Grade visual** com linhas de separação entre células para melhor legibilidade

## Instalação

```bash
cd ~/repos/vimsheet
cargo build --release
```

## Uso

```bash
# Iniciar com nova planilha
cargo run

# Abrir arquivo existente
cargo run planilha.json

# Após compilar
./target/release/vimsheet [arquivo]
```

## Modos

### Modo Normal (padrão)
Modo para navegação e comandos. A barra de status mostra "NORMAL" em verde.

### Modo Insert
Modo para editar o conteúdo de células. Pressione `i` ou `a` no modo Normal. A barra de status mostra "INSERT" em azul.

### Modo Visual
Modo para selecionar ranges de células. Pressione `v` no modo Normal. A barra de status mostra "VISUAL" em magenta.

### Modo Command
Modo para executar comandos. Pressione `:` no modo Normal. A barra de status mostra "COMMAND" em amarelo.

## Comandos de Navegação (Modo Normal)

| Comando | Descrição |
|---------|-----------|
| `h` | Mover para esquerda |
| `j` | Mover para baixo |
| `k` | Mover para cima |
| `l` | Mover para direita |
| `w` | Próxima coluna |
| `b` | Coluna anterior |
| `gg` | Primeira linha |
| `G` | Última linha |
| `0` | Primeira coluna |
| `$` | Última coluna |
| `Ctrl+d` | Scroll para baixo (10 linhas) |
| `Ctrl+u` | Scroll para cima (10 linhas) |

## Comandos de Edição (Modo Normal)

| Comando | Descrição |
|---------|-----------|
| `i` | Entrar no modo Insert |
| `a` | Entrar no modo Insert (após) |
| `v` | Entrar no modo Visual |
| `x` | Deletar conteúdo da célula atual |
| `dd` | Deletar linha inteira |
| `yy` | Copiar linha inteira |
| `p` | Colar conteúdo copiado |
| `u` | Undo (desfazer) |
| `:` | Entrar no modo Command |
| `Esc` | Voltar ao modo Normal |
| `Ctrl+c` | Sair do VimSheet |

## Comandos de Planilha (Modo Command)

Digite `:` para entrar no modo Command, depois digite o comando e pressione Enter.

| Comando | Descrição |
|---------|-----------|
| `:q` ou `:quit` | Sair |
| `:w [arquivo]` | Salvar arquivo |
| `:wq` | Salvar e sair |
| `:e <arquivo>` | Abrir arquivo (JSON ou CSV) |
| `:new` | Nova planilha em branco |
| `:addrow` | Adicionar linha no final |
| `:addcol` | Adicionar coluna no final |
| `:delrow [n]` | Deletar linha (atual ou número n) |
| `:delcol [A]` | Deletar coluna (atual ou letra A) |
| `:clear` | Limpar toda a planilha |
| `:csv <arquivo>` | Exportar para CSV |
| `:help` ou `:h` | Mostrar ajuda |

## Fórmulas

As fórmulas começam com `=` e são automaticamente calculadas ao pressionar Enter no modo Insert.

### Fórmulas Suportadas

| Fórmula | Descrição | Exemplo |
|---------|-----------|---------|
| `=SUM(range)` | Soma valores em um range | `=SUM(A1:A10)` |
| `=AVG(range)` | Média dos valores | `=AVG(B1:B5)` |
| `=COUNT(range)` | Conta quantos valores | `=COUNT(C1:C20)` |
| `=MAX(range)` | Valor máximo | `=MAX(D1:D10)` |
| `=MIN(range)` | Valor mínimo | `=MIN(E1:E10)` |
| `=A1+B1` | Operações aritméticas | `=A1*2`, `=A1/B2` |

### Referências de Células

Use a notação A1 para referenciar células:
- Colunas: A, B, C, ..., Z, AA, AB, ...
- Linhas: 1, 2, 3, ...

Exemplos:
- `=A1` - Referência simples
- `=A1+B1` - Soma de duas células
- `=A1*2` - Multiplicação
- `=SUM(A1:A10)` - Range vertical
- `=SUM(A1:E1)` - Range horizontal
- `=SUM(A1:C3)` - Range 2D (área)

## Exemplos de Uso

### Criar uma tabela de vendas

1. Inicie o VimSheet: `cargo run`
2. Pressione `i` para entrar no modo Insert
3. Digite "Produto" e pressione Enter
4. Continue adicionando cabeçalhos: Quantidade, Preço, Total
5. Navegue com `hjkl` e adicione dados
6. Na coluna Total, use fórmulas: `=B2*C2`
7. Salve com `:w vendas.json`

### Importar CSV

```bash
cargo run dados.csv
```

### Calcular estatísticas

1. Digite dados em uma coluna (ex: A1:A10)
2. Em outra célula, calcule: `=SUM(A1:A10)`
3. Média: `=AVG(A1:A10)`
4. Máximo: `=MAX(A1:A10)`

### Copiar e colar linhas

1. Posicione o cursor em uma linha
2. Pressione `yy` para copiar
3. Mova para outra linha
4. Pressione `p` para colar

### Selecionar e copiar range (Visual Mode)

1. Pressione `v` para entrar no modo Visual
2. Use `hjkl` para expandir a seleção
3. Pressione `y` para copiar ou `d` para deletar
4. Pressione `Esc` para voltar ao Normal
5. Pressione `p` para colar

## Formatos de Arquivo

### JSON (formato padrão)

Salva toda a estrutura da planilha incluindo células, fórmulas e metadados:

```bash
:w planilha.json
:e planilha.json
```

### CSV

Exporta apenas os valores calculados (sem fórmulas):

```bash
:csv export.csv
:e dados.csv  # Importa CSV
```

## Atalhos do Teclado

| Atalho | Descrição |
|--------|-----------|
| `Ctrl+c` | Sair (em qualquer modo) |
| `Esc` | Voltar ao modo Normal |
| `Enter` | Salvar célula (modo Insert) / Executar comando (modo Command) |
| `Backspace` | Deletar caractere (modo Insert/Command) |

## Arquitetura

O projeto está organizado em módulos:

- `main.rs` - Loop principal e setup do terminal
- `editor.rs` - Lógica do editor modal e controle de estado
- `sheet.rs` - Estrutura da planilha e gerenciamento de células
- `cell.rs` - Tipos de células (texto, número, fórmula)
- `formula.rs` - Avaliador de fórmulas
- `render.rs` - Renderização da interface usando Ratatui
- `command.rs` - Parser e executor de comandos
- `file_io.rs` - Salvar/carregar arquivos (JSON, CSV)

## Dependências

- **crossterm** - Manipulação do terminal e eventos de teclado
- **ratatui** - Framework para criar interfaces de usuário no terminal
- **serde** - Serialização/deserialização de dados
- **serde_json** - Suporte ao formato JSON
- **csv** - Leitura e escrita de arquivos CSV

## Limitações Conhecidas

- Redo não está implementado ainda
- Fórmulas não suportam parênteses aninhados complexos
- Ranges 3D não são suportados
- Sem suporte a macros ou scripts
- Sem formatação de células (cores, fontes, etc)

## Desenvolvimento Futuro

Possíveis melhorias:

- [ ] Implementar Redo
- [ ] Fórmulas mais complexas (IF, VLOOKUP, etc)
- [ ] Gráficos em ASCII
- [ ] Múltiplas planilhas (abas)
- [ ] Formatação condicional
- [ ] Busca e substituição
- [ ] Macros
- [ ] Suporte a plugins

## Licença

MIT

## Contribuindo

Contribuições são bem-vindas! Sinta-se livre para abrir issues ou pull requests.

## Autor

VimSheet - Uma planilha para amantes do Vim
