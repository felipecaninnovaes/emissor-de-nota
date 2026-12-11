---
title: "Implementação da 0005: certificado do escritório e e-CPF"
author: Felipe
date: 2026-12-11
branch: feat/0005-certificado-do-escritorio
cost: { minutes: 41, tokens: 418767 }
touches:
  - docs/arquitetura.md
  - docs/escopo.md
  - docs/fiscal.md
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/tasks.md
  - CHANGELOG.md
  - crates/app/src/comandos/empresas.rs
  - crates/app/src/comandos/escritorio.rs
  - crates/app/src/comandos/mod.rs
  - crates/app/src/main.rs
---

## Decided
- Escolha do certificado num ponto só: `Emissor::conectar` chama `Banco::abrir_certificado_escolhido` e devolve também o `Assinante` (escritório, e-CNPJ próprio, e-CPF próprio), usado só para a orientação da E0718.
- Validade, mensagem "do escritório" e E0718 ficam em `nfse-emissor/src/certificado.rs`; `CertificadoForaDaValidade` agora carrega a origem e tem `orientacao()`.
- `certificado_escolhido` (resumo sem cofre) substituiu `validade_certificado` e `certificado_resumo`, que saíram.
- Vencimentos: o certificado próprio só alerta em empresa com `certificado_usado = 'proprio'`; o do escritório entra com "usado por N empresa(s)".
- Cadastro de empresa nova em "do escritório": a tela confere antes se o certificado existe, para a recusa não deixar a empresa criada; a regra continua no backend.

## Tried and ruled out
- Builder do x509-cert para o .pfx de teste: exige `hazmat` para um perfil sem extensões padrão; o `PfxDeTeste` monta o TbsCertificate à mão.

## Watch out
- Testes do emissor com o certificado do escritório: `cenario_com(respostas, false)` cria a empresa sem certificado próprio; `usar_certificado_do_escritorio` importa um e-CNPJ gerado de outro CNPJ e passa a empresa a usá-lo.
- `SefinSimulada.certificados` guarda o thumbprint de cada conexão: use para provar qual certificado foi usado.
- `nfse-xml` tem dev-dep `nfse-cert` com a feature `teste`; o gerador nunca entra no binário.
