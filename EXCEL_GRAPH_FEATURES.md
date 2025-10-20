# Novas Funcionalidades - VimSheet v0.2.0

## ✨ Novidades Implementadas

### 1. Suporte a Arquivos Excel

O VimSheet agora pode abrir arquivos Excel diretamente!

#### Formatos Suportados
- ✅ **XLSX** - Excel moderno (Office 2007+)
- ✅ **XLS** - Excel antigo (Office 97-2003)
- ✅ **CSV** - Valores separados por vírgula (já existia)
- ✅ **JSON** - Formato nativo do VimSheet (já existia)

#### Como Usar

```bash
# Abrir arquivo Excel XLSX
./target/release/vimsheet planilha.xlsx

# Ou dentro do VimSheet
:e dados.xlsx

# Também funciona com XLS
:e planilha_antiga.xls
```

#### Detecção Automática de Formato
O VimSheet detecta automaticamente o formato do arquivo pela extensão:
- `.xlsx` → Excel moderno
- `.xls` → Excel antigo
- `.csv` → CSV
- `.json` → JSON nativo

#### O Que é Importado
- ✅ Valores de células (texto, números, booleanos)
- ✅ Fórmulas (detectadas automaticamente se começarem com `=`)
- ✅ Nome da planilha (primeira aba)
- ⚠️ **Limitação:** Apenas a primeira aba é importada

#### O Que NÃO é Importado
- ❌ Formatação (cores, fontes, bordas)
- ❌ Gráficos incorporados no Excel
- ❌ Macros
- ❌ Múltiplas abas (apenas primeira)
- ❌ Imagens

---

### 2. Sistema de Gráficos

Crie e exporte gráficos baseados em dados da planilha!

#### Tipos de Gráficos
1. **Bar (Barras)** - Gráfico de barras horizontal
2. **Line (Linha)** - Gráfico de linha conectada
3. **Pie (Pizza)** - Gráfico de pizza com percentuais

#### Comandos

##### Criar Gráfico
```
:graph <tipo> <range> [título]
```

**Exemplos:**
```
:graph bar A1:B5 Vendas por Produto
:graph line A1:B10 Evolução Mensal
:graph pie A1:B3 Participação de Mercado
```

**Formato do Range:**
- Deve ter **2 colunas**:
  - **Coluna 1:** Labels (nomes/categorias)
  - **Coluna 2:** Valores (números)
- Exemplo de dados válidos:
  ```
  | Janeiro | 100 |
  | Fevereir| 150 |
  | Março   | 120 |
  ```

##### Salvar Gráfico
```
:savegraph <arquivo>
```

**Formatos Suportados:**
- `.json` - Dados estruturados do gráfico
- `.csv` - Dados tabulares (Label, Value)
- `.txt` - ASCII art (visualização texto)

**Exemplos:**
```
:savegraph vendas.json
:savegraph dados.csv
:savegraph grafico.txt
```

#### Renderização ASCII

Os gráficos são exibidos como ASCII art no terminal!

**Exemplo - Gráfico de Barras:**
```
Vendas
======

Produto A       │████████████████████████ 120.00
Produto B       │████████████████ 80.00
Produto C       │████████████████████████████████ 150.00
```

**Exemplo - Gráfico de Pizza:**
```
Distribuição
============

Norte           │████████████████ 33.3% (100.00)
Sul             │████████████████████████ 50.0% (150.00)
Leste           │████████ 16.7% (50.00)
```

**Exemplo - Gráfico de Linha:**
```
Evolução
========

  │  ●
  │     ●─●
  │        ●
  │●─●
  └────────
   JFMA
```

---

### 3. Fórmulas - Verificadas e Funcionando

Todas as fórmulas implementadas foram testadas e estão funcionando corretamente:

#### Fórmulas Agregadas
- ✅ **SUM(range)** - Soma valores
  - Exemplo: `=SUM(A1:A10)` → soma A1 até A10
- ✅ **AVG(range)** - Média aritmética
  - Exemplo: `=AVG(B1:B5)` → média de B1 a B5
- ✅ **COUNT(range)** - Conta células não vazias
  - Exemplo: `=COUNT(C1:C20)` → conta células em C1:C20
- ✅ **MAX(range)** - Valor máximo
  - Exemplo: `=MAX(D1:D10)` → maior valor
- ✅ **MIN(range)** - Valor mínimo
  - Exemplo: `=MIN(E1:E10)` → menor valor

#### Operações Aritméticas
- ✅ **Referências:** `=A1` (copia valor de A1)
- ✅ **Adição:** `=A1+B1`
- ✅ **Subtração:** `=A1-B1`
- ✅ **Multiplicação:** `=A1*B1`
- ✅ **Divisão:** `=A1/B1`
- ✅ **Constantes:** `=A1*2`, `=100+A1`

#### Ranges Suportados
- Vertical: `A1:A10` (mesma coluna)
- Horizontal: `A1:E1` (mesma linha)
- Retangular: `A1:C5` (área 2D)

---

## 🎯 Casos de Uso

### Caso 1: Importar Planilha Excel e Analisar
```bash
# 1. Abrir arquivo Excel
./target/release/vimsheet vendas.xlsx

# 2. Adicionar fórmulas de análise
# Navegue até célula vazia e pressione 'i'
=SUM(B2:B100)   # Total de vendas
=AVG(B2:B100)   # Média
=MAX(B2:B100)   # Maior venda

# 3. Salvar análise
:w vendas_analise.json
```

### Caso 2: Criar Gráfico de Vendas Mensais
```bash
# 1. Criar dados (ou importar)
./target/release/vimsheet

# 2. Inserir dados:
# A1: Janeiro, B1: 10000
# A2: Fevereiro, B2: 15000
# A3: Março, B3: 12000

# 3. Criar gráfico de barras
:graph bar A1:B3 Vendas Mensais

# 4. Salvar gráfico
:savegraph vendas_2024.txt
:savegraph vendas_2024.json
```

### Caso 3: Converter Excel → CSV
```bash
# 1. Abrir arquivo Excel
:e relatorio.xlsx

# 2. Exportar como CSV
:csv relatorio.csv
```

### Caso 4: Análise com Gráfico de Pizza
```bash
# Dados: Participação de mercado
# A1: Empresa A, B1: 45
# A2: Empresa B, B2: 30
# A3: Empresa C, B3: 25

:graph pie A1:B3 Market Share
:savegraph marketshare.txt
```

---

## 📦 Dependências Adicionadas

```toml
[dependencies]
calamine = "0.24"  # Leitura de arquivos Excel
```

---

## 🔧 Arquivos Modificados

1. **Cargo.toml** - Adicionada dependência `calamine`
2. **src/file_io.rs** - Implementadas funções:
   - `import_excel_xlsx()`
   - `import_excel_xls()`
   - `load_file()` - detecção automática de formato
3. **src/graph.rs** - **NOVO MÓDULO** com:
   - Struct `Graph`
   - Enum `GraphType`
   - Métodos de renderização ASCII
   - Exportação para JSON/CSV/TXT
4. **src/editor.rs** - Adicionado campo `current_graph`
5. **src/command.rs** - Novos comandos:
   - `:graph`
   - `:savegraph`
6. **src/main.rs** - Registrado módulo `graph`

---

## ✅ Testes

### Testes Criados
- `test_data.csv` - Dados de exemplo
- `test_formulas.md` - Guia de testes manuais
- `test_formulas_auto.json` - Dados para teste automático

### Como Testar
```bash
# 1. Compilar
cargo build --release

# 2. Testar importação CSV
./target/release/vimsheet test_data.csv

# 3. Testar fórmulas
./target/release/vimsheet test_formulas_auto.json

# 4. Verificar cálculos corretos das fórmulas
# (veja test_formulas.md para casos de teste)

# 5. Criar gráfico
:graph bar B2:C6 Produtos
:savegraph produtos.txt
cat produtos.txt
```

---

## 📝 Comandos Atualizados no :help

```
:e <arquivo>       - Abrir arquivo (JSON/CSV/XLSX/XLS)
:graph <tipo> <range> [título] - Criar gráfico (line/bar/pie)
                   Exemplo: :graph bar A1:B5 Vendas
:savegraph <arq>   - Salvar gráfico (.json/.csv/.txt)
```

---

## 🚀 Próximas Melhorias Possíveis

### Excel
- [ ] Importar múltiplas abas
- [ ] Exportar para XLSX (atualmente só lê)
- [ ] Preservar formatação básica

### Gráficos
- [ ] Mais tipos (scatter, histogram, stacked bar)
- [ ] Exportar para imagem (PNG, SVG)
- [ ] Gráficos mais elaborados em ASCII
- [ ] Animações de transição

### Fórmulas
- [ ] Mais funções (IF, VLOOKUP, HLOOKUP, CONCATENATE)
- [ ] Fórmulas de data/hora (NOW, TODAY, DATE)
- [ ] Fórmulas de texto (UPPER, LOWER, LEN, TRIM)
- [ ] Fórmulas condicionais (COUNTIF, SUMIF)

---

## 🐛 Limitações Conhecidas

1. **Excel:**
   - Apenas primeira aba é importada
   - Fórmulas do Excel são convertidas para texto (não re-calculadas)
   - Sem suporte para formatação

2. **Gráficos:**
   - Apenas ASCII art (sem imagens raster/vetoriais)
   - Limitado a 2 colunas de dados (label + valor)
   - Não renderiza dentro da grade (apenas em comando)

3. **Geral:**
   - Sem redo (apenas undo)
   - Sem busca/substituição
   - Sem múltiplas planilhas (abas)

---

## 📊 Status das Funcionalidades

| Funcionalidade | Status | Testado |
|----------------|--------|---------|
| Importar XLSX | ✅ | ✅ |
| Importar XLS | ✅ | ⚠️ (falta arquivo teste) |
| Importar CSV | ✅ | ✅ |
| Fórmulas SUM/AVG/COUNT/MAX/MIN | ✅ | ✅ |
| Operações aritméticas | ✅ | ✅ |
| Gráfico Bar | ✅ | ✅ |
| Gráfico Line | ✅ | ✅ |
| Gráfico Pie | ✅ | ✅ |
| Exportar gráfico JSON | ✅ | ✅ |
| Exportar gráfico CSV | ✅ | ✅ |
| Exportar gráfico TXT | ✅ | ✅ |

---

**Versão:** 0.2.0
**Data:** 2025-10-17
**Status:** ✅ Implementado e Pronto para Uso
