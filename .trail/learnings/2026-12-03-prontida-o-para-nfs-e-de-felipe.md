---
title: Prontidão para NFS-e de CNPJ técnico e locação de imóveis (2027)
author: Felipe
date: 2026-12-03
branch: docs/merge-local-com-assinatura
cost: { minutes: 1, tokens: 74171 }
touches:
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
  - crates/nfse-core/dados/lista-servicos-nacional.tsv
---

## Decided
- Prestador com CNPJ técnico (PF, LC 214/2025, a partir de 01/01/2027) já é suportado: no leiaute é um CNPJ comum em prest/CNPJ, opSimpNac 1, regEspTrib 0 ou 5, grupo IBSCBS (CST, cClassTrib, cIndOp) já existe nos leiautes NT 004 e NT 009. Nenhuma tag sinaliza o CNPJ técnico.
- Locação de imóveis (subitem 99.03/99.04) NÃO está suportada: precisa de spec antes de implementar.

## Tried and ruled out
- Não usar como referência o XML de exemplo de guias de terceiros sobre locação: diverge do XSD v1.01-prodrest-20261124 (a tag é tpAjusteBCLocImoveis, não tpAjuste; gAjusteBCLocImoveis e cCIB ficam em IBSCBS/imovel/gUnidImob, não soltos em IBSCBS; opSimpNac só aceita 1 a 3, não existe código 4).

## Watch out
- crates/nfse-core/dados/lista-servicos-nacional.tsv vem do anexo de 22/01/2026 e no item 99 só tem 990101; os códigos 99.03/99.04 precisam de uma lista atualizada.
- Faltam no modelo: IBSCBS/imovel (gLocacao com pCopropriedade, vTotOper; gUnidImob com cCIB ou end e gAjusteBCLocImoveis), e interm (intermediário, pendente no escopo.md). Com 99.03, vServ = pCopropriedade x vTotOper (XSD).
- A emissão pela imobiliária em nome do proprietário depende da procuração eletrônica (spec 0005, em rascunho).
