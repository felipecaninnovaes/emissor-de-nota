---
title: DPS incerta com certificado vencido fica presa na reconciliação
author: Felipe
date: 2026-12-03
branch: main
cost: { minutes: 8, tokens: 13145 }
touches:
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
  - AGENTS.md
  - docs/workflow.md
  - crates/app/src/comandos/cofre.rs
---

## Decided
- Nada decidido ainda; diagnóstico para a spec. A "retentativa" na abertura é a reconciliação (consulta, não reenvio): `preparar_pendentes` + `reconciliar_em_segundo_plano` em crates/app/src/comandos/cofre.rs consultam a Sefin por DPS `enviando`/`incerta` a cada desbloqueio do cofre.
- A consulta usa o certificado ativo da empresa (`Emissor::conectar`); vencido, o mTLS falha e a DPS fica `incerta` para sempre. A tela de pendentes (configuracoes.js) só tem "Verificar", que falha igual.
- Validade do certificado só é conferida na importação (nfse-db empresas.rs, `vencido_em`); a emissão não confere, então envio com certificado vencido provavelmente cai no caminho incerto (deduzido, não reproduzido).

## Tried and ruled out
- Liberar a DPS para reenvio sem prova da Sefin: contraria a decisão da auditoria fase 2 e arrisca E0014 / nota real fora do sistema.

## Watch out
- Proposta em discussão: pular a reconciliação de empresas com certificado vencido; ação "encerrar sem verificar" que marca a DPS como situação nova sem devolver o número (coluna/situação em `dps` vai em ajustes.rs, minor, ADR por ser exceção à auditoria); barrar emissão com certificado vencido em `Emissor::validar` antes de reservar número.
