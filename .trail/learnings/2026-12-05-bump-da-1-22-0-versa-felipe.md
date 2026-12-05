---
title: "Bump da 1.22.0: versão minor por migração e CHECK novo"
author: Felipe
date: 2026-12-05
branch: chore/versao-1.22.0
cost: { minutes: 6, tokens: 44493 }
touches:
  - CHANGELOG.md
  - Cargo.lock
  - crates/app/Cargo.toml
---

## Decided
- 1.22.0 (minor): funcionalidades novas (locação, prévia em PDF, encerrar sem verificar) e mudança de esquema (migração 0011 `imovel` e situação `encerrada` no CHECK de `dps`, via ajustes.rs). A frase de resumo do changelog cita as duas e que versão anterior não lê banco com DPS encerrada.
- A versão só existe em crates/app/Cargo.toml e Cargo.lock (`cargo update -p emissor-nfse --offline`); não há outra cópia no repositório.

## Tried and ruled out
- Nada.

## Watch out
- `just check` depois do bump recompila o app inteiro e passa dos 10 min no Windows: rode em segundo plano.
