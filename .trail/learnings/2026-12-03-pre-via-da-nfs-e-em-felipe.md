---
title: Prévia da NFS-e em PDF (spec 0006) implementada
author: Felipe
date: 2026-12-03
branch: docs/spec-previa-da-nota-em-pdf
cost: { minutes: 47, tokens: 540530 }
touches:
  - docs/arquitetura.md
  - docs/specs/0006-previa-da-nota-em-pdf/spec.md
  - docs/specs/0006-previa-da-nota-em-pdf/tasks.md
  - docs/specs/README.md
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
  - CHANGELOG.md
  - crates/nfse-emissor/src/previa.rs
  - crates/nfse-emissor/src/testes.rs
  - crates/nfse-emissor/src/valores.rs
  - crates/app/ui/index.html
---

## Decided
- `nfse_pdf::gerar_previa(xml_dps, &Complemento, ..)` reaproveita o leiaute do DANFSe a partir do `infDPS`; o que só a Sefin preenche vem no `Complemento` (prestador do cadastro, endereço do `emit` da última NFS-e autorizada da empresa no mesmo ambiente, nomes de municípios e do cTribNac das tabelas do `nfse-core`, valores estimados).
- `Emissor::previa_pdf` passa por `validar`; nada é reservado, gravado nem enviado. Sem pasta de saída, carrega `Fontes::do_sistema()` na hora.
- Uma conta só para valores estimados: `nfse_emissor::valores::estimar(&Valores)`, usada pela revisão da tela Emitir, por `{valor_liquido}` e pela prévia.
- O comando `gerar_previa_pdf` abre o "Salvar como" no backend (o nome sugerido depende do tomador) e solta a guarda do emissor antes do diálogo.
## Tried and ruled out
- Mostrar o município de incidência fora do município da empresa: nas exceções do art. 3º da LC 116 quem apura é a Sefin; a prévia deixa "-".
## Watch out
- `iss_retido_desconhecido` só vale para operação tributável sem alíquota. Tratar ISS retido em exportação/imunidade/não incidência como desconhecido barrava a emissão com `{valor_liquido}` pedindo uma alíquota que o serviço já tinha.
- Com ISS retido sem alíquota, a prévia precisa deixar total retido e líquido em "-"; senão o PDF diz "retenções R$ 0,00" e líquido cheio.
- Testes do PDF conferem o `Registro` do `Pintor` (textos e QR), não o PDF: o krilla subconjunta fontes e comprime o conteúdo.
