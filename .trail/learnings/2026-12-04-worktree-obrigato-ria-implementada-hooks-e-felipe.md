---
title: "Worktree obrigatória implementada: hooks e limpeza"
author: Felipe
date: 2026-12-04
branch: chore/worktree-obrigatoria
cost: { minutes: 7, tokens: 53281 }
touches:
  - AGENTS.md
  - docs/workflow.md
  - justfile
---

## Decided
- guard-worktree.sh (PreToolUse Write|Edit|MultiEdit) recusa arquivo do checkout principal (git-dir == git-common-dir); libera fora do repo e ignorados pelo git.
- stop-check.sh usa o `.cwd` da sessão e não roda no checkout principal.
- limpar-worktrees.sh (SessionStart e `just limpar-worktrees [--simular]`) só remove worktree com commits próprios (reflog > 1 entrada), já ancestral da main local, sem alteração e sem mudança há 24 h (LIMPAR_WORKTREES_IDADE_MINIMA para testes).

## Tried and ruled out
- "Ancestral da main" sozinho: uma worktree recém-criada também é, e seria apagada no SessionStart da própria sessão.

## Watch out
- Worktree nova compila o OpenSSL embutido do zero; pelo Git Bash o /usr/bin/perl quebra o Configure. stop-check.sh exporta OPENSSL_SRC_PERL com o primeiro Perl fora do Git (Strawberry).
- `trail check` acusa "perl git" no stop-check: falso positivo, o código justamente evita o Perl do Git.
- Sessão isolada em worktree: o app recusa comandos compostos com git; rode um comando por chamada.
