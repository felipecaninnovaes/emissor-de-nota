---
title: "DANFSe v2.1: bloco do Simples aparece com traços para optante e ajustes do IBS/CBS são a soma da NT"
author: Felipe
date: 2026-12-12
branch: claude/kind-joliot-0efd8b
cost: { minutes: 9, tokens: 184225 }
id: l-42626240
scope: repo
status: active
src: agent
touches:
  - docs/specs/0010-danfse-nt-008-v1-03/spec.md
  - crates/nfse-pdf/src/dados.rs
  - crates/nfse-pdf/src/lib.rs
---

## Decided
- Bloco "Simples Nacional" (NT 008 v1.03): suprimido só para não optante (opSimpNac = 1); MEI e ME/EPP veem o bloco com "-" enquanto a Sefin não preenche os campos, que ainda não existem no XSD v1.02 de 08/12/2026.
- "Ajustes da Base de Cálculo" do IBS/CBS = soma dos campos da NT (vDescIncond + vCalcAjusteBCIBSCBS ou vCalcAjusteBCLocImoveis + vISSQN + vPis + vCofins + vAjusteBCIBSCBSComExt), em valor absoluto.
- Informações Complementares acima do limite: abrevia o xInfComp primeiro; se ainda não couber, corta o resto pelo fim. Totais aproximados sempre inteiros.
- Locação 99.03/99.04 mantém o texto atual nas Informações Complementares até a spec do DANFSe Especial.

## Tried and ruled out
- Mostrar o bloco do SN só quando vier dado no XML: desvia da nota 5, que só prevê suprimir para não optante.
- Ajustes como vServ − vBC: mais simples, mas não é o que a NT descreve.
- Recusar gerar o PDF quando o texto obrigatório não cabe: deixaria o usuário sem DANFSe num caso raro.
- Já trocar os rótulos da locação para "Inf. Imóvel - ...": mexeria duas vezes no mesmo texto, já que a locação vai para o DANFSe Especial.

## Watch out
- As descrições de regApIBSCBSSN e cAtvSN ainda não foram publicadas: mostra-se o código até a NT 009 trazê-las.

In the code: docs/specs/0010-danfse-nt-008-v1-03/spec.md; crates/nfse-pdf/src/dados.rs (ibs_cbs, complementares, totais_aproximados); crates/nfse-pdf/src/lib.rs (desenhar, renderizar).
