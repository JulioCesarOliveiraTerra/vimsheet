# Contribuindo para o VimSheet

Obrigado pelo interesse em contribuir com o VimSheet! Este documento fornece diretrizes para contribuições.

## Como Contribuir

### Reportar Bugs

1. Verifique se o bug já não foi reportado nas Issues
2. Crie uma nova Issue com:
   - Descrição clara do problema
   - Passos para reproduzir
   - Comportamento esperado vs atual
   - Versão do VimSheet e do Rust
   - Sistema operacional

### Sugerir Funcionalidades

1. Abra uma Issue descrevendo:
   - Qual funcionalidade você gostaria
   - Por que seria útil
   - Como deveria funcionar

### Fazer Modificações no Código

1. Fork o repositório
2. Crie um branch para sua feature: `git checkout -b feature/minha-feature`
3. Faça suas alterações
4. Teste suas mudanças: `cargo test && cargo run`
5. Formate o código: `cargo fmt`
6. Verifique com clippy: `cargo clippy`
7. Commit suas mudanças: `git commit -m "Add: descrição da feature"`
8. Push para o branch: `git push origin feature/minha-feature`
9. Abra um Pull Request

## Estrutura do Código

```
src/
├── main.rs       # Ponto de entrada e loop principal
├── editor.rs     # Lógica do editor modal (Normal, Insert, Visual, Command)
├── sheet.rs      # Estrutura da planilha (células, linhas, colunas)
├── cell.rs       # Tipos de células (texto, número, fórmula)
├── formula.rs    # Avaliador de fórmulas (=SUM, =AVG, etc)
├── render.rs     # Renderização da interface no terminal
├── command.rs    # Parser e executor de comandos
└── file_io.rs    # Salvar/carregar arquivos (.csv, formato próprio)
```

## Padrões de Código

### Estilo

- Use `cargo fmt` para formatação automática
- Siga as convenções do Rust (snake_case, CamelCase)
- Adicione comentários para lógica complexa
- Use nomes descritivos para variáveis e funções

### Commits

Prefixos recomendados:
- `Add:` - Nova funcionalidade
- `Fix:` - Correção de bug
- `Refactor:` - Refatoração de código
- `Docs:` - Alterações na documentação
- `Test:` - Adição ou modificação de testes
- `Style:` - Mudanças de formatação

Exemplos:
```
Add: Implementar suporte a fórmulas IF
Fix: Corrigir crash ao deletar última linha
Refactor: Simplificar parser de fórmulas
Docs: Atualizar guia de instalação
```

## Áreas que Precisam de Ajuda

### Funcionalidades Desejadas

- [ ] Implementar Redo
- [ ] Adicionar mais fórmulas (IF, VLOOKUP, COUNTIF, etc)
- [ ] Suporte a múltiplas planilhas (abas)
- [ ] Busca e substituição
- [ ] Macros
- [ ] Formatação de células (cores, alinhamento)
- [ ] Gráficos em ASCII
- [ ] Auto-completar fórmulas
- [ ] Highlighting de sintaxe para fórmulas
- [ ] Exportar para outros formatos (Excel, ODS)

### Melhorias de Performance

- [ ] Otimizar recálculo de fórmulas
- [ ] Implementar lazy loading para planilhas grandes
- [ ] Cache de fórmulas calculadas

### Testes

- [ ] Adicionar testes unitários para todos os módulos
- [ ] Testes de integração
- [ ] Testes de performance

### Documentação

- [ ] Adicionar mais exemplos
- [ ] Tutorial em vídeo
- [ ] Documentação da API interna
- [ ] Tradução para outros idiomas

## Testando

```bash
# Testes unitários (quando implementados)
cargo test

# Verificar formatação
cargo fmt -- --check

# Lint
cargo clippy

# Compilar e executar
cargo run

# Testar com arquivo de exemplo
cargo run examples/vendas.csv
```

## Ambiente de Desenvolvimento

### NixOS

```bash
cd ~/repos/vimsheet
nix-shell
```

### Outros sistemas

```bash
# Certifique-se de ter Rust instalado
rustc --version
cargo --version

# Clone o repositório
git clone https://github.com/seu-usuario/vimsheet.git
cd vimsheet

# Compile e execute
cargo run
```

## Diretrizes de Pull Request

1. **Um PR, uma funcionalidade** - Mantenha PRs focados
2. **Testes** - Adicione testes quando possível
3. **Documentação** - Atualize README se necessário
4. **Descrição clara** - Explique o que foi mudado e por quê
5. **Sem código comentado** - Remova código morto
6. **Commits limpos** - Use rebase se necessário

## Código de Conduta

- Seja respeitoso e inclusivo
- Aceite críticas construtivas
- Foque no que é melhor para a comunidade
- Mostre empatia com outros membros

## Licença

Ao contribuir, você concorda que suas contribuições serão licenciadas sob a mesma licença do projeto (MIT).

## Dúvidas?

- Abra uma Issue com a tag "question"
- Entre em contato através das Issues do GitHub

---

Obrigado por ajudar a melhorar o VimSheet!
