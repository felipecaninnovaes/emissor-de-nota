---
title: "Procuração na API da Sefin: confirmado em fonte oficial"
author: Felipe
date: 2026-12-11
branch: claude/frosty-davinci-ee65c8
cost: { minutes: 4, tokens: 65647 }
touches:
  - docs/escopo.md
---

## Decided
- Confirmado em fonte oficial (FAQ NFS-e v1.5 de 23/11/2026, item 17.7; notícia gov.br de 31/10/2026): desde 01/11/2026 as APIs de Emissão e Distribuição aceitam mTLS e assinatura da DPS com o certificado do procurador (PF ou PJ), com procuração eletrônica do serviço NFS-e no Portal de Serviços da RFB. Vale para emissão, cancelamento, substituição, manifestação e consultas; vale também na Produção Restrita.
- Sem procuração: E0718. Responsável legal do CNPJ e matriz/filiais (mesma raiz) dispensam procuração.
- ADN (manual contribuintes v1.1, 03/11/2026): GET /DFe/{NSU} ganhou cnpjConsulta/cpfConsulta; outra inscrição sem procuração = E2245; resposta traz TipoConsulta (InscricaoCertificado, CnpjBase, Procuracao).
## Tried and ruled out
- Guia do Emissor Web v1.3 (tópico 11) exige login no gov.br; não lido. Código de serviço "00233" e a confirmação pelo procurador só aparecem em blogs, não confirmados.
- Relato em fórum (04/11) de HTTP 500 "CNPJ Autor" no cancelamento por procuração; sem resolução.
## Watch out
- docs/escopo.md:47 ainda diz que não há indicação de suporte: desatualizado.
- empresas.rs `importar_certificado` recusa certificado de outro CNPJ (`pertence_a`).
- Municípios com webservice próprio não entram nisso (o app só fala com a Sefin Nacional).
