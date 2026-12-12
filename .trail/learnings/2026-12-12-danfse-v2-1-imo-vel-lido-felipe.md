---
title: "DANFSe v2.1: imóvel lido nas duas posições e xInfComp abreviado também no desenho"
author: Felipe
date: 2026-12-12
branch: feat/danfse-nt-008-v1-03
cost: { minutes: 23, tokens: 339324 }
id: l-9a89681e
scope: repo
status: active
src: agent
touches:
  - crates/nfse-pdf/src/testes.rs
  - CHANGELOG.md
  - crates/nfse-pdf/src/dados.rs
  - crates/nfse-pdf/src/lib.rs
  - crates/nfse-pdf/tests/fixtures/nfse-exemplo.danfse.txt
  - docs/specs/0010-danfse-nt-008-v1-03/plan.md
  - docs/specs/0010-danfse-nt-008-v1-03/tasks.md
---

## Decided
- A nota 10 da NT 008 v1.03 descreve CIB, CEP e inscrição imobiliária direto no grupo IBSCBS/imovel, mas no XSD v1.02 (08/12/2026) eles ficam em cada gUnidImob. O DANFSe lê as duas posições para o imóvel fora da locação.
- A regra "só o xInfComp é abreviado" vale no limite de 2.000 caracteres e também no espaço da caixa no desenho: o Danfse guarda o xInfComp como ficou no texto (inf_cont) e o desenho reaplica a abreviação antes de cortar pelo fim.
- Na prévia, "Ajustes da Base de Cálculo" fica "-" (spec 0006, R10), mesmo com desconto e PIS/COFINS na DPS: o ISS dela é estimado.

## Tried and ruled out
- Abreviar o xInfComp só nos dados (2.000 caracteres): na página o corte pelo fim podia sumir com "NFS-e Subst." ou "Núm. Ped.", que a NT manda mostrar inteiros.
- Separar as Informações Complementares numa struct com as partes: obrigaria mudar todos os testes que leem o texto; como "Inf. Cont." é sempre a primeira parte, basta guardar o xInfComp à parte.

## Watch out
- As tags do Simples (regApIBSCBSSN, cAtvSN, vReceitaBrutaSN, gTribSN) ainda não estão no XSD; quando saírem, conferir nomes e posições (questão em aberto da spec 0010).
- O trail check acusa falsos positivos nesta área por palavras soltas no CHANGELOG e nos testes ("pela base", "modelo como chave", "nota por sefin"); não são conflitos reais.

In the code: crates/nfse-pdf/src/dados.rs (complementares, abreviar_inf_cont, ajustes_base, simples_nacional); crates/nfse-pdf/src/lib.rs (linhas_que_cabem, simples_nacional, renderizar).
