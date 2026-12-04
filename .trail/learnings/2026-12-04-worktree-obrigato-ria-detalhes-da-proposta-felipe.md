---
title: "Worktree obrigatória: detalhes da proposta e do app"
author: Felipe
date: 2026-12-04
branch: main
cost: { minutes: 3, tokens: 43725 }
touches:
  - anexo-b-nbs2-lista-servico-nacional-snnfse-v1.01-20260122.xlsx
  - anexo_viii-tabela-correlacao-v01-02-00-20261026.xlsx
  - AGENTS.md
  - docs/workflow.md
---

## Decided
- Proposta detalhada (ainda não implementada, aguardando o usuário): hook PreToolUse guard-worktree.sh que recusa Write/Edit em arquivo do repo quando `git rev-parse --git-dir` == `--git-common-dir` (checkout principal); stop-check.sh usando `.cwd` do input; `just limpar-worktrees` removendo só worktrees limpas cuja branch é ancestral da main (`git merge-base --is-ancestor`), chamada no session-start.sh; documentar em AGENTS.md e docs/workflow.md.
- `target/` separado por worktree (sem CARGO_TARGET_DIR compartilhado, que serializa builds pelo lock do cargo); a limpeza é que contém o disco.

## Tried and ruled out
- Lembrar o agente a cada pedido: não escala (ver learning anterior do mesmo dia).

## Watch out
- No app, `auto_archive_on_pr_close` estava desligado; ligá-lo é configuração da conta (ccd_settings), não do repo. Merge local --ff-only + push da main faz o GitHub marcar o PR como merged, então o auto-archive funciona com o fluxo do projeto.
- Um `cd` para dentro de `.claude/worktrees/...` no Bash muda a pasta de trabalho da sessão inteira; use subshell `( cd ... )` para só ler outra worktree.
