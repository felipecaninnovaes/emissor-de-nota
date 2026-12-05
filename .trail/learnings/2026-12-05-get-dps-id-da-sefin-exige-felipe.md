---
title: "GET /dps/{id} da Sefin exige só os 42 números, sem o prefixo DPS"
author: Felipe
date: 2026-12-05
branch: fix/consulta-dps-sem-prefixo
cost: { minutes: 12, tokens: 42073 }
touches:
  - CHANGELOG.md
  - crates/nfse-nacional/src/lib.rs
  - crates/nfse-nacional/src/mensagens.rs
  - docs/fiscal.md
---

## Decided
- `ClienteSefin::consultar_dps` tira o prefixo "DPS" do Id antes de montar a URL (`id_na_consulta`, crates/nfse-nacional/src/lib.rs). O `DpsId` continua com 45 caracteres no `infDPS` e no banco.
- Conferido com curl na Produção Restrita em 05/12/2026: com o prefixo, 400 E2400 "O ID da DPS deve conter 42 números"; sem ele, 404 E2404 em JSON `{"tipoAmbiente":0,"erro":{"codigo":"E2404",...}}` (chave minúscula, em `erro`), que `resultado_consulta_dps` já reconhece.

## Tried and ruled out
- Id mal montado no app: `DpsId::novo` gera o formato certo e todos os caminhos usam essa função.
- Seguir as bibliotecas da comunidade (marciotisouza, pynfse-nacional, RicardoBiazin): todas mandam o prefixo nessa rota, e a Sefin recusa. O manual oficial não diz o formato do `{id}`.

## Watch out
- Na Produção a rota não foi conferida; se a Sefin de Produção exigir o prefixo, o "Verificar" e o "Consultar na Sefin" falham lá com E2400.
- A CLI `nfse-poc consultar-dps` usa `consultar_dps`, então segue a mesma regra.
