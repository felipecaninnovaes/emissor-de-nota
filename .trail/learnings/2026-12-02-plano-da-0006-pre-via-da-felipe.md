---
title: "Plano da 0006: prévia da nota em PDF"
author: Felipe
date: 2026-12-02
branch: docs/spec-previa-da-nota-em-pdf
cost: { minutes: 6, tokens: 217243 }
touches:
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
  - docs/specs/0006-previa-da-nota-em-pdf/plan.md
  - docs/specs/0006-previa-da-nota-em-pdf/tasks.md
---

## Decided
- O nfse-pdf monta o DANFSe a partir do infDPS mais um struct interno `Sefin` (o que só a Sefin preenche). `ler` preenche `Sefin` a partir do infNFSe. A prévia (`ler_previa`) o preenche a partir de um `Complemento` montado pelo nfse-emissor. Nenhum XML de NFS-e falso é montado.
- O nfse-pdf continua sem depender do nfse-core. O emissor resolve os nomes de municípios e a lista de serviços e os passa no Complemento.
- Base, ISS, retido e líquido saem de uma função só, `nfse_emissor::valores::estimar(&Dps)`, usada pela revisão (`previa_dps`), por `montagem::valor_liquido` e pela prévia.
- Endereço do prestador: vem do `emit/enderNac` da última NFS-e autorizada da empresa no mesmo ambiente; sem nota, "-".
- O comando gera os bytes antes de abrir o "Salvar como", para que um erro de fonte não deixe diálogo nem arquivo.

## Tried and ruled out
- Extrair o texto do PDF nos testes: o krilla subconjunta as fontes e comprime o conteúdo. Em vez disso, o `Pintor` registra os textos escritos e se o QR foi desenhado.
- Chamar `salvar_arquivo` pela interface e depois um comando com o caminho: o nome sugerido depende do tomador da DPS, que só o backend tem.

## Watch out
- O Emissor só carrega Fontes quando há pasta de saída (`com_pasta`/`definir_pasta`). A prévia precisa cair em `Fontes::do_sistema()` sem pasta.
- `montar_dps` usa nDPS provisório 1 e sempre deixa os descontos em None; a revisão nunca mostrou desconto.
- Fixar o `Debug` do `Danfse` do fixture ANTES de refatorar `dados::ler`, para provar que o DANFSe não mudou.
