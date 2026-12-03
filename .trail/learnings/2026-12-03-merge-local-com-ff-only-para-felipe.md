---
title: Merge local com --ff-only para manter as assinaturas na main
author: Felipe
date: 2026-12-03
branch: docs/merge-local-com-assinatura
cost: { minutes: 5, tokens: 21618 }
touches:
  - AGENTS.md
  - docs/workflow.md
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
  - crates/app/ui/js/emitir.js
  - crates/nfse-emissor/src/arquivo.rs
  - docs/specs/0006-previa-da-nota-em-pdf/tasks.md
  - Cargo.lock
  - Cargo.toml
  - crates/nfse-core/Cargo.toml
  - crates/nfse-emissor/Cargo.toml
---

## Decided
- O merge de PR é local, com `git merge --ff-only <branch>` e push da `main`, nunca pelo botão "Rebase and merge" do GitHub. Está no AGENTS.md (Branches) e em docs/workflow.md (Git).
- O merge é do usuário: o agente mostra os comandos. O hook guard-git.sh bloqueia push direto para a `main` feito pelo agente.
- Para impedir o botão: ruleset da `main` com "Require signed commits" (e "Require linear history").
## Tried and ruled out
- "Create a merge commit" e "Squash and merge": o GitHub assina o commit que cria, mas o projeto quer histórico linear e sem squash.
## Watch out
- O "Rebase and merge" recria cada commit (committer = conta do GitHub) sem assinatura, mesmo quando daria fast-forward. A `main` ficou sem assinaturas de 11/11 a 03/12/2026 por isso.
- Conferir assinatura: `git cat-file -p <commit> | grep gpgsig` ou `gh api repos/<dono>/<repo>/commits/<sha> --jq .commit.verification`. Com assinatura SSH sem allowedSignersFile, `%G?` local não ajuda.
- Texto com "git push origin main" dentro de um comando Bash (heredoc) dispara o guard-git.sh: escreva o arquivo com Write/script à parte.
