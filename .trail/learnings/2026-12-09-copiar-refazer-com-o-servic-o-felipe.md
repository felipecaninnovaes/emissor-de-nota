---
title: "Copiar/refazer com o serviço usado, troca de serviço e alíquota ISS 0%"
author: Felipe
date: 2026-12-09
branch: fix/copia-servico-descricao-aliquota-zero
cost: { minutes: 10, tokens: 150071 }
touches:
  - CHANGELOG.md
  - crates/app/ui/index.html
  - crates/app/ui/js/emitir.js
  - crates/nfse-db/src/ajustes.rs
  - crates/nfse-db/src/dps.rs
  - crates/nfse-emissor/src/copia.rs
  - crates/nfse-emissor/src/lib.rs
  - crates/nfse-emissor/src/montagem.rs
  - crates/nfse-emissor/src/testes.rs
  - docs/fiscal.md
---

## Decided
- Copiar, refazer e substituir escolhiam o serviço pelo código (cTribNac + NBS), e vinha o primeiro por nome: com dois serviços de mesmo código (com e sem retenção) vinha o errado. Agora `Emissor::emitir` grava `dps.servico_id` (`registrar_servico_da_dps`, antes de `registrar_envio`) e `copia.rs` usa esse serviço se ainda está ativo; senão volta à escolha pelo código (notas antigas).
- A coluna `dps.servico_id` vem do ajuste `dps_servico_id` em `nfse-db/src/ajustes.rs`, depois de `dps_situacao_encerrada` (que recria a tabela com lista fixa de colunas). Sem chave estrangeira: `excluir_empresa` apaga serviços.
- Alíquota ISS 0% no serviço vira `None` em `tributacao_da_nota` (montagem.rs): `pAliq` zerado no Simples sem retenção era recusado pela Sefin.
- Emitir: trocar o serviço pergunta (confirmar) antes de substituir uma descrição diferente da do modelo aplicado (`descricaoAplicada`); a do modelo anterior, sem mudança, é trocada direto.
## Tried and ruled out
- `json_extract(modelo_json, ...)`, como na chave substituída: o serviço do cadastro não está no modelo da DPS (nfse_core::Dps), e pôr um id de cadastro no modelo fiscal mistura camadas.
## Watch out
- `aplicarServico` também roda ao copiar/refazer (notas.js) e ao recarregar a lista; a pergunta fica só no listener de change do #servico.
