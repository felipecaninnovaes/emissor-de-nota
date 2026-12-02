---
title: "Prévia em PDF da DPS (análise, sem implementar)"
author: Felipe
date: 2026-12-02
branch: fix/ind-dest-em-inf-dps
cost: { minutes: 2, tokens: 78028 }
touches:
  - Cargo.lock
  - servidor/Cargo.lock
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
---

## Decided
Análise apenas. Recomendação: `nfse-pdf` ganha uma entrada de prévia que lê só o `infDPS` e recebe um complemento calculado no backend (nomes de municípios por `nfse_core::municipios`, descrição do cTribNac por `nfse_core::lista_servicos`, base/ISS/líquido estimados), com `Situacao::Previa`: marca d'água, sem chave, sem número e sem QR. Botão na revisão da tela Emitir, depois de `validar_pedido` (não reserva número e não grava no banco).
## Tried and ruled out
Montar um XML de "NFS-e falsa" em volta da DPS para reaproveitar `gerar_danfse` sem mudança: cria um arquivo que parece NFS-e e contraria a regra de um único gerador de XML.
## Watch out
`dados::ler` exige `infNFSe`. Vêm só da Sefin: chave, nNFSe, dhProc, cStat, xLoc*, cLocIncid, xTribNac, `emit` (nome e endereço do prestador; a DPS do prestador não traz) e `valores` (vBC, pAliqAplic, vISSQN, vTotalRet, vLiq), além dos totais de IBS/CBS. O cadastro `Empresa` não tem endereço: dá para pegar `emit/enderNac` da última NFS-e autorizada da empresa. O cálculo do líquido e do ISS retido já está em `previa_dps` (app): extraia-o para o `nfse-emissor` em vez de copiá-lo.
