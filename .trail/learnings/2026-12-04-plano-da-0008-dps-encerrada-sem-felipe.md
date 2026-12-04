---
title: "Plano da 0008: DPS encerrada sem verificar e certificado vencido"
author: Felipe
date: 2026-12-04
branch: docs/spec-dps-presa-com-certificado-vencido
touches:
  - docs/specs/0008-dps-incerta-com-certificado-vencido/spec.md
  - docs/specs/0008-dps-incerta-com-certificado-vencido/plan.md
  - docs/specs/0008-dps-incerta-com-certificado-vencido/tasks.md
---

## Decided
- Situação nova `encerrada` em SituacaoDps e no CHECK de `dps`, por ajuste novo em ajustes.rs que recria a tabela (padrão de dps_unica_por_ambiente; o SQL tem de copiar enviado_em, resposta_sefin e chave_recebida e recriar os índices dps_situacao e dps_empresa_id).
- Encerrada continua bloqueando o mês da recorrência e a linha da planilha/e-mail (filtros NOT IN ('rejeitada','cancelada') ficam como estão).
- A validade do certificado é lida das datas no banco (valido_de/valido_ate), sem cofre; conferida em validar_com, preparar_pendentes e reconciliar, nunca em Emissor::conectar (cancelamento e eventos fora do escopo).
- ADR da 0008 é a 0020: a 0019 está reservada na branch feat/0007.

## Tried and ruled out
- Coluna `encerrada_em` mantendo `incerta`: toda consulta por incerta teria de excluí-la.
- Filtro de situações na lista de notas: não existe (só filtra por mês); a encerrada aparece com selo.

## Watch out
- O número da DPS nunca volta para uso em nenhuma situação: o contador `numeracao` só sobe; "liberar" grava `rejeitada` e libera o mês/linha, não o número.
- certificado_resumo só traz valido_ate; valido_de no futuro também conta como vencido (como CertificadoInfo::vencido_em).
- cofre.rs do app não tem testes: a lógica de pular empresas vencidas fica em preparar_pendentes (nfse-emissor), testável com SefinSimulada.
