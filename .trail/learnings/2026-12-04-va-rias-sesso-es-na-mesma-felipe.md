---
title: "Várias sessões na mesma pasta: stop-check pega o trabalho da outra"
author: Felipe
date: 2026-12-04
branch: feat/0007-locacao-de-imoveis
cost: { minutes: 2, tokens: 26107 }
touches:
  - CHANGELOG.md
  - crates/nfse-emissor/src/lib.rs
  - crates/nfse-emissor/src/testes.rs
  - docs/fiscal.md
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/tasks.md
  - anexo-b-nbs2-lista-servico-nacional-snnfse-v1.01-20260122.xlsx
  - anexo_viii-tabela-correlacao-v01-02-00-20261026.xlsx
---

## Decided
- Nada implementado ainda. Proposta em aberto: worktree obrigatória para editar (hook PreToolUse que recusa Write/Edit no checkout principal), stop-check olhando o cwd da sessão, `just limpar-worktrees` (só worktrees limpas com branch já na main) rodando no SessionStart, e auto-archive do app ao fechar o PR.

## Tried and ruled out
- Avisar a cada pedido para usar worktree: não escala com vários agentes; correções surgem no meio do desenvolvimento.

## Watch out
- `.claude/hooks/stop-check.sh` usa `CLAUDE_PROJECT_DIR`, não o cwd da sessão: roda `just check` no checkout principal. Uma sessão que não editou nada é bloqueada pelo trabalho pela metade de outra sessão na mesma pasta.
- Worktrees das sessões ficam em `.claude/worktrees/`; o auto-archive do app é configuração da conta, não do projeto.
