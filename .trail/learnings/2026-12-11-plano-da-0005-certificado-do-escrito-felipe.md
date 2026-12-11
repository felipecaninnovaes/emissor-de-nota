---
title: "Plano da 0005: certificado do escritório e e-CPF"
author: Felipe
date: 2026-12-11
branch: feat/0005-certificado-do-escritorio
cost: { minutes: 8, tokens: 209267 }
touches:
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/plan.md
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/tasks.md
---

## Decided
- A spec 0005 aprovada (com e-CPF, R11 e R12) estava na branch docs/spec-0005-procuracao-e-ecpf, não na main; a branch feat/0005-certificado-do-escritorio parte dela.
- Certificado do escritório em tabela própria (certificado_escritorio), escolha em empresa.certificado_usado ('proprio'|'escritorio'), certificado.documento para saber se o próprio é e-CPF; tudo na migração 0012 (nada na tabela dps).
- Emissor::conectar é o ponto único da escolha; validar_com, certificado_fora_da_validade, preparar_pendentes e reconciliar passam a usar a validade do escolhido.
- Orientação da E0718 depende do assinante (escritório / e-CPF próprio / e-CNPJ próprio): fica no nfse-emissor, não em nfse_nacional::mensagens (que é estática por código).
- e-CPF: CPF no otherName 2.16.76.1.3.1, posições 8..19 (antes vem a data de nascimento). O e-CNPJ traz o CPF do responsável em 2.16.76.1.3.4, que não deve ser lido como e-CPF.
## Tried and ruled out
- Certificado do escritório na tabela certificado com empresa_id nulo: empresa_id é NOT NULL e há UNIQUE (empresa_id, thumbprint); exigiria recriar a tabela.
- .pfx de e-CPF como fixture versionada: a spec pede gerar no teste. p12-keystore 0.4.1 tem KeyStore::writer e x509-cert 0.2 tem a feature builder; dá para gerar sem dependência nova de produção.
## Watch out
- auditar_em exige empresa_id i64; o certificado do escritório não tem empresa (plano: impl Into<Option<i64>>).
- VencimentoCertificado.empresa_id vira Option ao incluir o certificado do escritório.
- Os testes de XSD (nfse-xml/src/dps.rs) são #[ignore] e precisam do xmllint no PATH.
