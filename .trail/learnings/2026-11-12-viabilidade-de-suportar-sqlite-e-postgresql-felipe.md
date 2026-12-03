---
title: Viabilidade de suportar SQLite e PostgreSQL ao mesmo tempo
author: Felipe
date: 2026-11-12
branch: main
cost: { minutes: 1, tokens: 7931 }
---

## Decided
Nada decidido: foi só análise. O acesso a dados está todo em `nfse-db` (~6,3 mil linhas, ~140 queries, struct `Banco` com `SqlitePool`), e o app só usa a API do `Banco`; essa fronteira ajuda. A reserva de número (`reservar_dps`, `UPDATE ... RETURNING`) já é atômica e funcionaria no Postgres. Recomendação: em vez de cada desktop conectar direto num Postgres, usar o servidor (`servidor/`, axum + Postgres) como API que reserva os números, com o app sempre no SQLite local.

## Tried and ruled out
`sqlx::Any` para um código só: perde as macros conferidas na compilação, e o dialeto difere (`?` × `$1`, PRAGMA, VACUUM INTO, `ajustes.rs` que recria a tabela `dps`). Duas implementações atrás de uma trait duplicam o SQL e as migrações e dobram a matriz de testes.

## Watch out
O dialeto SQL é a parte menor do trabalho. As maiores: (1) o cofre — com SQLCipher a chave sai da senha mestra local, e no Postgres compartilhado todos precisariam da mesma chave para abrir os .pfx; (2) a privacidade entre usuários exigiria login e permissões, que a ADR 0002 não prevê; (3) a concorrência na resposta incerta — duas máquinas podem consultar ou reenviar a mesma DPS em `enviando`, então é preciso trava ou lease por DPS; (4) o backup `.nfbk` depende de VACUUM INTO; (5) o escritório passa a manter um Postgres (TLS, credenciais em cada desktop).
