---
title: "DANFSe v2.1: ajustes da base só com IBS/CBS na nota, imóvel lido nas duas posições e xInfComp abreviado também no desenho"
author: Felipe
date: 2026-12-12
branch: feat/danfse-nt-008-v1-03
cost: { minutes: 12, tokens: 42107 }
id: l-decd8a40
scope: repo
status: active
replaces: l-9a89681e
src: agent
touches:
  - CHANGELOG.md
  - crates/nfse-pdf/src/dados.rs
  - crates/nfse-pdf/src/testes.rs
  - docs/fiscal.md
  - docs/specs/0010-danfse-nt-008-v1-03/spec.md
  - crates/nfse-pdf/src/lib.rs
  - docs/arquitetura.md
  - docs/specs/0010-danfse-nt-008-v1-03/tasks.md
  - docs/specs/README.md
---

## Decided
- "Ajustes da Base de Cálculo" do IBS/CBS só é somado quando a NFS-e traz o grupo IBSCBS da Sefin; sem ele (nota sem IBS/CBS e a prévia) sai "-". Sem base de IBS/CBS não há o que ajustar, e a soma aparecia sozinha num quadro todo em traço (achado da revisão da spec 0010).
- A nota 10 da NT 008 v1.03 descreve CIB, CEP e inscrição imobiliária direto no grupo IBSCBS/imovel, mas no XSD v1.02 (08/12/2026) eles ficam em cada gUnidImob. O DANFSe lê as duas posições para o imóvel fora da locação.
- A regra "só o xInfComp é abreviado" vale no limite de 2.000 caracteres e também no espaço da caixa no desenho: o Danfse guarda o xInfComp como ficou no texto (inf_cont) e o desenho reaplica a abreviação antes de cortar pelo fim.

## Tried and ruled out
- Somar os ajustes com o que estivesse no XML, mesmo sem IBSCBS: segue a letra da primeira versão do R3, mas mostra um ajuste de base que não existe.
- Abreviar o xInfComp só nos dados (2.000 caracteres): na página o corte pelo fim podia sumir com "NFS-e Subst." ou "Núm. Ped.", que a NT manda mostrar inteiros.
- Separar as Informações Complementares numa struct com as partes: obrigaria mudar todos os testes que leem o texto; como "Inf. Cont." é sempre a primeira parte, basta guardar o xInfComp à parte.

## Watch out
- Em teste de desenho, conferir um valor curto ("1") não prova a célula: o fixture já desenha "1" no número e na série da DPS. Use um valor que só aquela célula mostra.
- As tags do Simples (regApIBSCBSSN, cAtvSN, vReceitaBrutaSN, gTribSN) ainda não estão no XSD; quando saírem, conferir nomes e posições (questão em aberto da spec 0010).
- O trail check acusa falsos positivos nesta área por palavras soltas no CHANGELOG, nos testes e no fiscal.md ("pela base", "modelo como chave", "nota por sefin", "xsd novo"); não são conflitos reais.

In the code: crates/nfse-pdf/src/dados.rs (ajustes_base, complementares, abreviar_inf_cont, simples_nacional); crates/nfse-pdf/src/lib.rs (linhas_que_cabem, renderizar); crates/nfse-pdf/src/testes.rs (regime_de_apuracao_do_ibs_cbs_pelo_sn).
