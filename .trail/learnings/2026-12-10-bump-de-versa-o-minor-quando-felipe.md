---
title: "Bump de versão: minor quando há coluna nova em dps via ajustes.rs"
author: Felipe
date: 2026-12-10
branch: chore/versao-1.23.0
cost: { minutes: 4, tokens: 57085 }
touches:
  - CHANGELOG.md
  - Cargo.lock
  - crates/app/Cargo.toml
---

## Decided
- 1.22.1 -> 1.23.0: a seção Não publicado tinha feat (novo nome do app) e coluna nova em `dps` (`servico_id`), criada em ajustes.rs e sem arquivo de migração. Mudança de esquema conta como migração para o semver: no mínimo minor.
- A frase de resumo da versão no CHANGELOG cita a mudança de esquema ("criada ao abrir o banco, sem nova migração").
- `cargo update -p emissor-nfse --offline` atualiza só a entrada do app no Cargo.lock.

## Tried and ruled out
- Pôr `fix(deps)` (lettre/RUSTSEC) no CHANGELOG: não é visível para quem usa o app, então fica de fora, como nas versões anteriores.

## Watch out
- A frase de abertura do CHANGELOG lista todas as versões com data; acrescentar a nova ali.
- Commit do release só depois que o usuário conferir.
