# 0008 — Tarefas

Cada tarefa: um commit, `just check` verde ao terminar, um teste que a prova.

- [x] **T1** — ADR 0020: encerrar DPS incerta sem prova da Sefin
  - Requisitos: R4, R6
  - Arquivos: `docs/decisoes/0020-encerrar-dps-incerta-sem-verificar.md` (via `/adr`)
  - Teste: — (documento)
  - Verificar: `just check`

- [x] **T2** — Situação `encerrada` e ajuste que recria a tabela `dps`
  - Requisitos: R6
  - Arquivos: `crates/nfse-db/src/dps.rs` (`SituacaoDps`), `crates/nfse-db/src/ajustes.rs`, `crates/nfse-db/ajustes/dps_situacao_encerrada.sql`
  - Teste: `ajustes::testes` — banco no formato antigo com DPS `incerta` e eventos recebe o ajuste sem perder linhas; ajuste rodado duas vezes sem efeito; banco novo aceita `'encerrada'`
  - Verificar: `just test -p nfse-db`

- [x] **T3** — Encerrar no banco, validade do certificado e autorização da encerrada
  - Requisitos: R4, R6, R7, R8
  - Arquivos: `crates/nfse-db/src/dps.rs` (`encerrar_sem_verificar`, `registrar_autorizacao`), `crates/nfse-db/src/empresas.rs` (`validade_certificado`)
  - Teste: `dps::testes` — CA4 (fora de `dps_pendentes`, próxima reserva usa o número seguinte), CA6, CA7, CA10, segunda tentativa recusada; `registrar_autorizacao` sobre encerrada
  - Verificar: `just test -p nfse-db`

- [x] **T4** — Emissão recusada com certificado vencido
  - Requisitos: R9
  - Arquivos: `crates/nfse-emissor/src/lib.rs` (`certificado_vencido`, `validar_com`)
  - Teste: `testes::certificado_vencido_recusa_emissao_sem_reservar_numero` (CA11) e caso com `valido_de` no futuro
  - Verificar: `just test -p nfse-emissor`

- [x] **T5** — Abertura pula empresas vencidas e "Verificar" não conecta
  - Requisitos: R1, R2, R3
  - Arquivos: `crates/nfse-emissor/src/reconciliacao.rs` (`Pendentes`, `preparar_pendentes`, `reconciliar`), `crates/app/src/comandos/cofre.rs`
  - Teste: `testes::abertura_pula_empresa_com_certificado_vencido` (CA1), `testes::aviso_por_empresa_com_certificado_vencido` (CA2), `testes::verificar_com_certificado_vencido_nao_conecta` (CA3)
  - Verificar: `just test -p nfse-emissor`

- [x] **T6** — Encerrar no emissor e verificar a encerrada
  - Requisitos: R4, R7
  - Arquivos: `crates/nfse-emissor/src/reconciliacao.rs` (`encerrar_sem_verificar`, `reconciliar_com`)
  - Teste: `testes::envio_em_curso_nao_pode_ser_encerrado` (CA5), `testes::encerrada_achada_na_sefin_fica_autorizada` (CA8), `testes::encerrada_sem_nota_na_sefin_continua_encerrada` (CA9)
  - Verificar: `just test -p nfse-emissor`

- [x] **T7** — Interface: encerrar com confirmação, selo e Verificar na encerrada
  - Requisitos: R3, R4, R5, R6, R7
  - Arquivos: `crates/app/src/comandos/notas.rs`, `crates/app/src/main.rs`, `crates/app/ui/js/notas.js`, `configuracoes.js`, `util.js`, `crates/app/ui/estilo.css`, `CHANGELOG.md`
  - Teste: CA12, conferência manual no app pelo usuário, com cópia do banco
  - Verificar: `just check` e `just run`

- [ ] **T8** — Documentação
  - Requisitos: R1–R9 (documento dono)
  - Arquivos: `docs/fiscal.md`, `docs/specs/0008-dps-incerta-com-certificado-vencido/spec.md` (status `implementada`)
  - Teste: —
  - Verificar: `just check`

## Notas de desvio
<!-- T#: o que mudou em relação ao plano e por quê -->
- T2: a recriação da tabela `dps` passou para `recriar_dps` (ajustes.rs), usada pelos dois ajustes, para não duplicar o código.
- T4: o auxiliar ficou `Emissor::certificado_fora_da_validade`, com `CertificadoForaDaValidade` (vencido ou ainda não válido, para a mensagem dizer a data certa), e o teste usa `Banco::definir_validade_certificado` (feature `teste` do nfse-db), porque o emissor não acessa o banco direto.
