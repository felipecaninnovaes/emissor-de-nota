---
title: Bump de versão patch (release)
author: Felipe
date: 2026-12-07
branch: chore/versao-1.22.1
cost: { minutes: 4, tokens: 51493 }
touches:
  - CHANGELOG.md
  - Cargo.lock
  - crates/app/Cargo.toml
  - AGENTS.md
---

## Decided
- Bump patch segue o AGENTS.md: branch chore/versao-X.Y.Z a partir da main, version em crates/app/Cargo.toml, Cargo.lock com `cargo update -p emissor-nfse --offline` (só muda a linha do pacote), changelog com `## Não publicado` renomeada, resumo curto no estilo das patch anteriores ("Correção de ... Sem nova migração nem mudança no esquema do banco.") e a data na frase de abertura.

## Tried and ruled out
- Editar o Cargo.lock à mão: desnecessário, o cargo update offline resolve sem baixar nada.

## Watch out
- Conferir com `git branch -r --contains <commit>` que as correções já estão na origin/main antes do bump; a tag só depois do merge ff-only, na main atualizada.
