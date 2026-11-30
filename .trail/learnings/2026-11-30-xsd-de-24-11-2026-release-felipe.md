---
title: XSD de 24/11/2026 (Release 2 da NT 009) move indDest para infDPS
author: Felipe
date: 2026-11-30
branch: docs/spec-cancelamento-em-lote
cost: { minutes: 3, tokens: 88885 }
---

## Decided
- O pacote de Produção Restrita esquemas-xsd-producao-restrita-20261124.zip (gov.br/nfse, documentacao-tecnica/producao-restrita) só muda tiposComplexos e tiposSimples em relação ao de 20/10. DPS_v1.01.xsd e os demais arquivos continuam iguais.
- Mudança que quebra o emissor: `indDest` (obrigatório) e `dest` saíram do grupo `IBSCBS` e viraram filhos de `TCInfDPS`, entre `toma` e `interm`. O `gerar_dps` (nfse-xml/src/dps.rs) ainda os emite dentro de `IBSCBS`. Com o XSD novo, o xmllint recusa até a DPS de exemplo ("Expected is indDest" antes de `serv`). A Produção recebe o Release 2 em 07/12/2026.
- Outras mudanças do pacote, que o emissor não usa: verCalcIBSCBS (preenchido pela Sefin na NFS-e); vAjusteBCIBSCBSComExt; no comExt, vServMoeda passou a vFatura opcional, nDI/nRE passaram a nDUIMP (15 posições) e nDUE (14), e entrou nContCambio; mdPrestacao ganhou o valor 5; cMun do evento (subitens 12.13 e 17.10); grupo condominios (99.05).

## Tried and ruled out
- Ler só o PDF da NT: o XSD publicado mostra exatamente onde `indDest` fica.

## Watch out
- `indDest` agora é obrigatório em `infDPS` mesmo sem o grupo IBSCBS (Simples Nacional), então toda DPS NT 009 precisa dele.
- Se o leiaute NT 009 de 20/10 continuar existindo como opção na Produção depois de 07/12, ele também precisa ser revisto. A escolha de leiaute é por ambiente (`LeiauteDps`).
