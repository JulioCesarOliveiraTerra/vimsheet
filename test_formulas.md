# Teste de Fórmulas - VimSheet

## Testes Manuais

### 1. Teste SUM
- Abra o VimSheet
- Digite valores em A1:A5 (ex: 10, 20, 30, 40, 50)
- Em A6, digite: `=SUM(A1:A5)`
- Resultado esperado: 150

### 2. Teste AVG
- Em B6, digite: `=AVG(A1:A5)`
- Resultado esperado: 30

### 3. Teste COUNT
- Em C6, digite: `=COUNT(A1:A5)`
- Resultado esperado: 5

### 4. Teste MAX
- Em D6, digite: `=MAX(A1:A5)`
- Resultado esperado: 50

### 5. Teste MIN
- Em E6, digite: `=MIN(A1:A5)`
- Resultado esperado: 10

### 6. Teste Operações Aritméticas
- Em F1, digite: `=A1+A2`
- Resultado esperado: 30 (se A1=10, A2=20)
- Em F2, digite: `=A1*2`
- Resultado esperado: 20
- Em F3, digite: `=A3/2`
- Resultado esperado: 15 (se A3=30)

### 7. Teste Range Horizontal
- Em G1:G5, digite valores (100, 200, 300, 400, 500)
- Em H1, digite: `=SUM(A1:G1)`
- Resultado esperado: 110 (10+100 das duas células)

### 8. Teste Import CSV
- Execute: `:e test_data.csv`
- Verifique se dados foram carregados corretamente
- Colunas: Produto, Quantidade, Preço, Total

### 9. Teste Gráfico
- Após carregar test_data.csv
- Execute: `:graph bar B1:B5 Quantidade de Produtos`
- Deve mostrar gráfico ASCII de barras
- Execute: `:savegraph grafico.txt`
- Verifique arquivo grafico.txt

## Resultados Esperados

✅ SUM: soma correta
✅ AVG: média correta
✅ COUNT: contagem correta
✅ MAX: valor máximo correto
✅ MIN: valor mínimo correto
✅ Aritmética: cálculos corretos
✅ Import CSV: dados carregados
✅ Gráficos: ASCII art gerado

## Comandos Úteis

- `:e test_data.csv` - Carregar CSV
- `:w teste.json` - Salvar
- `:csv export.csv` - Exportar para CSV
- `:graph bar A1:B10 Título` - Criar gráfico
- `:savegraph output.json` - Salvar gráfico
- `:help` - Ajuda
