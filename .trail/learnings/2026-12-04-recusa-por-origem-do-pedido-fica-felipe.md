---
title: Recusa por origem do pedido fica em validar_com
author: Felipe
date: 2026-12-04
branch: feat/0007-locacao-de-imoveis
cost: { minutes: 27, tokens: 105309 }
touches:
  - CHANGELOG.md
  - crates/nfse-emissor/src/lib.rs
  - crates/nfse-emissor/src/testes.rs
  - docs/fiscal.md
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/tasks.md
---

## Decided
Regra que depende de onde o pedido veio (recorrência, lote do mês, planilha, e-mail) vai em `Emissor::validar_com` (nfse-emissor/src/lib.rs), olhando `pedido.origem`. Todos esses caminhos já passam por ela: `listar_recorrencias` (lote), `validar_importado` (prévia da planilha e do e-mail) e `emitir`. Foi assim na R13 da spec 0007 (locação só pela tela Emitir).

## Tried and ruled out
Pôr a recusa em `emitir_recorrencia`, `importacao::resolver` ou no comando `recorrencias.rs`: duplicaria a conferência e deixaria a prévia/lote sem a mensagem.

## Watch out
O e-mail importado usa `Origem::Planilha`, então pega as mesmas regras da planilha. Mensagem em `regras` vence a DPS inválida em `impedimento()`, por isso aparece na emissão no lugar do erro genérico de `Dps::validar`.
