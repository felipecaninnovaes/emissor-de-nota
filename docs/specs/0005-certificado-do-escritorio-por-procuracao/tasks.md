# 0005 — Tarefas

Cada tarefa: um commit, `just check` verde ao terminar, um teste que a prova.

- [x] **T1** — ADR 0021: certificado do escritório e e-CPF próprio
  - Requisitos: R2, R3, R11
  - Arquivos: `docs/decisoes/0021-certificado-do-escritorio-e-ecpf.md` (via `/adr`)
  - Teste: — (documento)
  - Verificar: `just check`

- [x] **T2** — CPF do e-CPF, `inscricao()` e gerador de `.pfx` de teste
  - Requisitos: R1, R11
  - Arquivos: `crates/nfse-cert/src/lib.rs`, `crates/nfse-cert/Cargo.toml` (feature `teste`)
  - Teste: `testes::ecpf_gerado_tem_cpf`, `testes::cpf_malformado_fica_sem_documento`, testes atuais do e-CNPJ inalterados
  - Verificar: `just test -p nfse-cert`

- [x] **T3** — Migração 0012 e opção `certificado_usado` da empresa
  - Requisitos: R2
  - Arquivos: `crates/nfse-db/migrations/0012_certificado_escritorio.sql` (CRLF), `crates/nfse-db/src/empresas.rs` (`CertificadoUsado`, `Empresa`)
  - Teste: `empresas::testes::empresas_existentes_ficam_com_certificado_proprio` (CA4), `como_texto`/`FromStr`
  - Verificar: `just test -p nfse-db`

- [x] **T4** — e-CPF como certificado próprio e conferência comum
  - Requisitos: R11
  - Arquivos: `crates/nfse-db/src/empresas.rs` (`conferir_certificado`, `importar_certificado`, `CertificadoImportado`), `crates/app/src/comandos/empresas.rs` (assinatura)
  - Teste: CA15, CA16, CA17, CA2 (com o gerador)
  - Verificar: `just test -p nfse-db`

- [x] **T5** — Certificado do escritório no banco, escolha e vencimentos
  - Requisitos: R1, R3, R7, R8, R10
  - Arquivos: `crates/nfse-db/src/empresas.rs` (funções do escritório, `definir_certificado_usado`, `certificado_escolhido`, `validade_certificado_escolhido`, `certificados_vencendo`), `crates/nfse-db/src/lib.rs` (`auditar_em`)
  - Teste: CA1, CA1b, CA2, CA3, CA5, CA11, CA12, CA13; aviso na troca de documento
  - Verificar: `just test -p nfse-db`

- [x] **T6** — Emissor conecta e valida pelo certificado escolhido
  - Requisitos: R4, R5, R12
  - Arquivos: `crates/nfse-emissor/src/certificado.rs` (novo), `lib.rs` (`conectar`, `validar_com`), `reconciliacao.rs`, `testes.rs` (`SefinSimulada` registra o thumbprint)
  - Teste: CA6, CA7, CA8, CA8b, CA18
  - Verificar: `just test -p nfse-emissor`

- [x] **T7** — Orientação da E0718 conforme o certificado usado
  - Requisitos: R6
  - Arquivos: `crates/nfse-emissor/src/certificado.rs` (`Assinante`, `orientacao_e0718`), `lib.rs` (`mensagem_rejeicao`, `desfecho`), `cancelamento.rs`
  - Teste: CA9 (sem segundo envio), CA10, CA10b, na emissão e no cancelamento
  - Verificar: `just test -p nfse-emissor`

- [x] **T8** — DPS assinada pelo escritório e pelo e-CPF no XSD
  - Requisitos: CA14 (invariante do XML)
  - Arquivos: `crates/nfse-xml/src/dps.rs` (testes), `crates/nfse-xml/Cargo.toml` (dev-dependency do `nfse-cert` com `teste`)
  - Teste: NT 004 e NT 009 pelo `xmllint` (`#[ignore]`), `<prest>` com o CNPJ da empresa
  - Verificar: `just test -p nfse-xml -- --ignored`

- [x] **T9** — Interface: certificado do escritório, opção por empresa, selos e alertas
  - Requisitos: R1, R2, R3, R7, R9, R10, R11
  - Arquivos: `crates/app/src/comandos/escritorio.rs` (novo), `comandos/empresas.rs`, `comandos/mod.rs`, `main.rs`, `ui/index.html`, `ui/js/configuracoes.js`, `empresas.js`, `navegacao.js`, `trava.js`, `ui/estilo.css`, `CHANGELOG.md`
  - Teste: CA19, conferência manual no app pelo usuário, com cópia do banco
  - Verificar: `just check` e `just run`

- [x] **T10** — Documentação
  - Requisitos: R1–R12 (documento dono)
  - Arquivos: `docs/fiscal.md`, `docs/escopo.md`, `docs/arquitetura.md`, `docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md` (status `implementada`)
  - Teste: —
  - Verificar: `just check`

## Notas de desvio
<!-- T#: o que mudou em relação ao plano e por quê -->
- T2: o gerador (`nfse_cert::teste::PfxDeTeste`) monta o `TbsCertificate` e assina com o `rsa` direto, sem a feature `builder` do `x509-cert` (o perfil sem extensões padrão exige `hazmat`). A feature `teste` só liga `rsa/getrandom`; nenhuma dependência nova no `Cargo.lock`.
- T5: as funções do escritório e da escolha ficaram no módulo novo `nfse-db/src/escritorio.rs`. Os nomes mudaram: `certificado_escolhido` devolve o `ResumoCertificado` (titular, documento e validade, sem o cofre) e substitui o `validade_certificado_escolhido` do plano; `abrir_certificado_escolhido` abre o `.pfx`; `certificado_escritorio` traz o resumo e as empresas que o usam. Nos vencimentos, o certificado próprio só alerta nas empresas em "próprio": o de uma empresa que usa o do escritório não é usado e alertaria à toa.
- T9: a conferência manual do CA19 no app (`just run`, com uma cópia do banco) fica com o usuário. Os alertas de vencimento (`trava.js`, Configurações) não mudaram: o texto "Certificado do escritório (usado por N empresa(s))" já vem do banco. No cadastro de empresa nova em "do escritório", a tela confere antes se o certificado do escritório existe, para a recusa não deixar a empresa criada; a regra continua no `definir_certificado_usado`. Sai `Banco::certificado_resumo`, trocado por `certificado_escolhido`.
- Revisão: o campo "Certificado usado" tinha ido para o diálogo de Tomador (corrigido para o de Empresa). Empresa arquivada e reativada volta ao certificado próprio, com auditoria; o certificado do escritório sem empresas não entra nos vencimentos; em Editar, o cadastro é salvo antes da troca de certificado; `certificado_escritorio` lê sem `BEGIN IMMEDIATE`.
