---
title: Emissão por procuração eletrônica na API da Sefin
author: Felipe
date: 2026-12-01
branch: fix/ind-dest-em-inf-dps
cost: { minutes: 1, tokens: 2700 }
touches:
  - crates/nfse-db/src/empresas.rs
  - docs/escopo.md
---

## Decided
- Nada implementado ainda; só pesquisa. Segundo notícia do Contábeis (25/11/2026) citando o FAQ oficial da NFS-e v1.5 (24/11/2026, gov.br/nfse/pt-br/perguntas-frequentes#tema-28), a API aceita DPS enviada (mTLS) e assinada com o certificado do procurador (ex.: e-CNPJ do escritório) quando há procuração eletrônica vigente na Receita para o serviço da NFS-e.
- O leiaute não muda: `<emit>` continua com o CNPJ do cliente; não há campo para o procurador.
- Sem procuração: rejeição E0718 ("Assinatura deve ser do emitente da DPS"). E0717 = assinatura ausente/ilegível.

## Tried and ruled out
- Fonte primária (FAQ gov.br) não foi lida; Mixvale deu 403. Um blog diz que o certificado precisa ser do contribuinte mesmo com procuração, o que contradiz o FAQ citado. Confirmar antes de implementar.

## Watch out
- `importar_certificado` (crates/nfse-db/src/empresas.rs) recusa certificado de CNPJ diferente da empresa (`pertence_a`); suportar procuração exige certificado do escritório compartilhado e trocar essa regra.
- docs/escopo.md ainda diz "em aberto / sem indicação de que a API aceite"; atualizar quando decidir.
- O app não consegue checar a procuração antes do envio; só descobre pelo E0718. Teste real só pelo usuário, na Produção Restrita.
