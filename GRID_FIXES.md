# Correções da Grade - VimSheet

## ✅ Problemas Corrigidos

### 1. Título Misturado com Grade
**Problema:** Linha do topo desenhada manualmente causava conflito
**Solução:** Removido título manual, usando `Block` do Ratatui com `.title()`

### 2. Limite Artificial de 8 Colunas
**Problema:** Código limitava `.min(8)`, não aproveitando largura da tela
**Solução:** Cálculo dinâmico baseado na largura real do terminal

### 3. Células Não Preenchiam Tela
**Problema:** Cálculos conservadores de `visible_rows` e `visible_cols`
**Solução:** Algoritmo otimizado para usar toda área disponível

---

## 🔧 Mudanças Implementadas

### Arquivo: `src/render.rs`

#### 1. Cálculo de Colunas Visíveis (linhas 91-94)

**Antes:**
```rust
let visible_cols = (area.width / 15).saturating_sub(1).min(8);
// ❌ Limite fixo de 8 colunas
```

**Depois:**
```rust
let col_width = 12;
let row_num_width = 5;
let total_col_width = col_width + 1; // +1 para │

let available_width = (area.width as usize).saturating_sub(row_num_width + 2);
let visible_cols = (available_width / total_col_width)
    .min(sheet.cols.saturating_sub(start_col));
// ✅ Calcula baseado na largura real, sem limite artificial
```

#### 2. Cálculo de Linhas Visíveis (linhas 98-100)

**Antes:**
```rust
let visible_rows = (area.height - 5) / 2;
// ❌ Cálculo conservador
```

**Depois:**
```rust
// 1 header + 1 sep + N*(1 dados + 1 sep) - cada row usa 2 linhas
let available_height = (area.height as usize).saturating_sub(4);
let visible_rows = (available_height / 2)
    .min(sheet.rows.saturating_sub(start_row));
// ✅ Usa toda altura disponível
```

#### 3. Título com Block (linhas 193-199)

**Antes:**
```rust
// Título desenhado manualmente
let title_line = format!("{}{}{}...");
lines.push(título);
// ❌ Conflito com bordas
```

**Depois:**
```rust
let paragraph = Paragraph::new(lines)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" {} ", sheet.name))
            .border_style(Style::default().fg(Color::Cyan))
    );
// ✅ Título integrado ao Block
```

---

## 📊 Resultado Visual

### Antes (com problemas)
```
────────────────────────────────────────────  ← Linha cortada
│     │ A          │ B          │ C     ... │
├─────┼────────────┼────────────┼──────────  ← Incompleto
│ 1   │            │            │       ... │
...
(máximo 8 colunas, não preenche tela)
```

### Depois (corrigido)
```
┌─ Untitled ──────────────────────────────┐  ← Título OK
│     │ A    │ B    │ C    │ D    │ E  ... │  ← Header completo
├─────┼──────┼──────┼──────┼──────┼────────┤
│  1  │      │      │      │      │     ...│
├─────┼──────┼──────┼──────┼──────┼────────┤
│  2  │      │      │      │      │     ...│
...
(preenche toda a tela horizontalmente e verticalmente)
└─────┴──────┴──────┴──────┴──────┴────────┘
```

---

## 🎯 Comportamento Esperado

### Colunas
- ✅ **Dinâmicas:** Ajustam automaticamente à largura do terminal
- ✅ **Sem limite:** Mostra quantas couberem (não mais 8)
- ✅ **Scroll horizontal:** Funciona para ver colunas além da tela

### Linhas
- ✅ **Preenchem tela:** Usa toda altura disponível
- ✅ **Scroll vertical:** Funciona para ver linhas além da tela
- ✅ **Cada linha ocupa 2 linhas de terminal:** 1 para dados + 1 para separador

### Título
- ✅ **Integrado:** Parte da borda superior do Block
- ✅ **Sem conflito:** Não interfere com a grade
- ✅ **Estilo consistente:** Cor ciano como antes

---

## 📏 Fórmulas de Cálculo

### Largura Disponível para Colunas
```
available_width = terminal_width - row_number_col - 2_borders
visible_cols = available_width / (col_width + 1_separator)
```

**Exemplo:** Terminal com 120 chars
```
available_width = 120 - 5 - 2 = 113
visible_cols = 113 / 13 = 8.6 → 8 colunas
```

**Exemplo:** Terminal com 200 chars
```
available_width = 200 - 5 - 2 = 193
visible_cols = 193 / 13 = 14.8 → 14 colunas ✅
```

### Altura Disponível para Linhas
```
available_height = terminal_height - 4 (header+sep+borders)
visible_rows = available_height / 2 (cada row usa 2 linhas)
```

**Exemplo:** Terminal com 40 linhas
```
available_height = 40 - 4 = 36
visible_rows = 36 / 2 = 18 linhas
```

---

## ✅ Verificações

- ✅ Conteúdo salvo em memória (HashMap) - já funcionava
- ✅ Scroll horizontal funciona - já funcionava
- ✅ Scroll vertical funciona - já funcionava
- ✅ Colunas agora preenchem tela - **CORRIGIDO**
- ✅ Linhas agora preenchem tela - **CORRIGIDO**
- ✅ Título não conflita - **CORRIGIDO**

---

## 🧪 Como Testar

```bash
cd ~/repos/vimsheet
cargo build --release
./target/release/vimsheet
```

**Teste 1: Colunas Dinâmicas**
1. Redimensione o terminal (mais largo)
2. Note que mais colunas aparecem automaticamente
3. Use `l` para navegar para direita e ver scroll

**Teste 2: Linhas Preenchem Tela**
1. Observe que linhas vão até o final da tela
2. Use `j` para navegar para baixo
3. Scroll funciona automaticamente

**Teste 3: Título**
1. Observe "Untitled" no topo dentro da borda
2. Sem conflito ou linhas cortadas
3. Borda ciano completa

---

## 🎨 Detalhes Técnicos

### Por que cada linha usa 2 linhas de terminal?
```
│  1  │ dado  │ dado  │  ← Linha 1: dados
├─────┼───────┼───────┤  ← Linha 2: separador
│  2  │ dado  │ dado  │  ← Linha 3: dados
├─────┼───────┼───────┤  ← Linha 4: separador
```

Isso permite linhas horizontais completas entre cada linha de dados.

### Por que `saturating_sub`?
Previne underflow se terminal for muito pequeno:
```rust
.saturating_sub(4)  // Se height < 4, retorna 0 (não crasho!)
```

### Por que `.min(sheet.cols - start_col)`?
Garante que não tentamos renderizar colunas além do fim da planilha:
```rust
// Se planilha tem 10 colunas e tela cabe 15:
visible_cols = min(15, 10) = 10  ✅ Correto
```

---

## 🚀 Performance

- **Sem impacto:** Apenas cálculos matemáticos simples
- **Renderização eficiente:** Só renderiza células visíveis
- **Scroll suave:** HashMap lookup é O(1)

---

## 📝 Resumo das Linhas Modificadas

| Linhas | Mudança | Tipo |
|--------|---------|------|
| 83-100 | Cálculos de visible_cols/rows | Reescrita |
| 106-109 | Remoção de título manual | Deletado |
| 193-199 | Block com título integrado | Novo |

**Total:** ~30 linhas modificadas
**Complexidade:** Baixa
**Impacto:** Alto (visual muito melhor)

---

**Status:** ✅ CORRIGIDO
**Versão:** 0.2.1 (Grid Fixes)
**Data:** 2025-10-17
