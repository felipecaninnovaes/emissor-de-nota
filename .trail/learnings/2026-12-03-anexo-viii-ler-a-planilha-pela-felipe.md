---
title: "Anexo VIII: ler a planilha pela posição da célula (correção do plano da 0007)"
author: Felipe
date: 2026-12-03
branch: feat/0007-locacao-de-imoveis
cost: { minutes: 6, tokens: 66165 }
touches:
  - CHANGELOG.md
  - crates/nfse-core/dados/lista-servicos-nacional.tsv
  - crates/nfse-core/dados/nbs.tsv
  - crates/nfse-core/examples/gerar_lista_servicos.rs
  - crates/nfse-core/src/lib.rs
  - crates/nfse-core/src/lista_servicos.rs
  - crates/nfse-db/src/servicos.rs
  - docs/desenvolvimento.md
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/plan.md
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/spec.md
---

## Decided
- A correlação de locação (`dados/correlacao-locacao.tsv`) é gerada pelo `gerar_lista_servicos`, que agora exige o anexo B e o anexo VIII. Os subitens de locação entram na lista com o grupo do item 99 do anexo B; código que o anexo B já traga prevalece.
- Toda combinação tem NBS, cIndOp e cClassTrib; o gerador falha se faltar algum.

## Tried and ruled out
- Ler .xlsx com um script Python só com stdlib, juntando as células `<c>` em sequência: o XML omite as células vazias e as colunas se desalinham. Foi isso que levou o learning do plano da 0007 a dizer, errado, que 99.03.04/05 não têm cClassTrib (têm 200027).

## Watch out
- Para inspecionar planilha, usar o próprio gerador (calamine) ou a referência da célula (`r="I1526"`).
- O nome do anexo B vindo do gov.br mudou de `anexo_b-..._v1-01-...` para `anexo-b-...-v1.01-...`, com o mesmo conteúdo; a linha `# fonte:` mudou só por isso.
