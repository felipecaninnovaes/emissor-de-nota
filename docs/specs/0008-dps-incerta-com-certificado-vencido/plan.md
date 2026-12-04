# 0008 — Plano técnico

- **Spec:** [spec.md](spec.md)
- **Status:** aprovado

## Abordagem
A DPS encerrada ganha uma situação própria, `encerrada` ("Encerrada sem verificar"), em `SituacaoDps` (`crates/nfse-db/src/dps.rs:24-63`) e no `CHECK` da tabela `dps`.

**Mudança no `CHECK`.** Migração não pode alterar a tabela `dps`, então a troca entra num ajuste novo, `dps_situacao_encerrada`, no fim de `ajustes::aplicar` (`crates/nfse-db/src/ajustes.rs:10-15`). Ele segue o padrão de `dps_unica_por_ambiente` (`:66-95`):
- confere no `sqlite_master` se o `CHECK` já tem `'encerrada'` e pula se tiver;
- desliga as `foreign_keys` e abre uma transação;
- roda o SQL de `ajustes/dps_situacao_encerrada.sql`, que recria a tabela com as 17 colunas, inclusive `enviado_em`, `resposta_sefin` e `chave_recebida`, e os índices `dps_situacao` e `dps_empresa_id`;
- roda o `foreign_key_check` antes do commit.

**O que não precisa mudar.** As consultas que filtram por situação já tratam a encerrada como a spec pede, sem alteração:
- `dps_pendentes` e `envios_pendentes` só olham `enviando`/`incerta`, então a encerrada sai da verificação e da lista de pendentes;
- `listar_notas` mostra todas menos `reservada`;
- a recorrência e as importações só liberam o mês ou a linha com `rejeitada`/`cancelada`. A encerrada continua bloqueando, porque a nota pode existir na Sefin;
- o número não volta: o contador `numeracao` só sobe (`reservar_dps`, `dps.rs:154`).

**Validade do certificado.** É conferida pelas datas gravadas no banco, sem o cofre e sem rede. A consulta nova `validade_certificado(empresa_id)` devolve `valido_de` e `valido_ate` do certificado ativo, pois `certificado_resumo` não traz `valido_de`. Em `nfse-emissor`, a função auxiliar `certificado_vencido(empresa_id) -> Option<NaiveDate>` trata como vencido também o `valido_de` no futuro, como `CertificadoInfo::vencido_em` (`crates/nfse-cert/src/lib.rs:110`). Essa função é usada em três lugares:
- **R9:** em `validar_com` (`crates/nfse-emissor/src/lib.rs:400-402`), uma regra a mais, ao lado de "sem certificado". `emitir` para em `impedimento()` antes de `reservar_dps`, e as prévias mostram a regra.
- **R1/R2:** `preparar_pendentes` (`crates/nfse-emissor/src/reconciliacao.rs:85`) passa a devolver `Pendentes { verificar, puladas }`, com uma `EmpresaPulada { nome, quantidade, vencimento }` por empresa vencida. `iniciar` (`crates/app/src/comandos/cofre.rs:58-94`) põe uma linha por empresa em `Abertura.pendencias` e só manda `verificar` para `reconciliar_em_segundo_plano`.
- **R3:** `Emissor::reconciliar` (`reconciliacao.rs:19`) confere antes de `conectar` e devolve `ErroEmissao::Regra` com a data e a orientação.

A validade não é conferida em `Emissor::conectar`, porque cancelamento e eventos estão fora de escopo.

**Encerrar.** O encerramento tem duas camadas:
- `Emissor::encerrar_sem_verificar(dps_id)` recusa `enviando` dentro de `janela_reconciliacao` (a mesma conta de `reconciliar_com`), `chave_recebida` e qualquer outra situação;
- depois chama `Banco::encerrar_sem_verificar`, que faz o `UPDATE` condicional (`situacao IN ('enviando','incerta') AND chave_recebida IS NULL`) e grava `auditar_em(…, "dps_encerrada_sem_verificar", …)` na mesma transação, como o cancelamento (`dps.rs:663-692`).

**Verificar depois de encerrar (R7).** `reconciliar_com` aceita `Encerrada`:
- com a nota na Sefin, grava como hoje. Para isso, `registrar_autorizacao` (`dps.rs:489`) passa a aceitar `'encerrada'` no `WHERE`;
- com 404 e E2404, devolve que a DPS continua encerrada, sem `liberar_para_reenvio`.

**Interface.** A tela ganha:
- o comando `encerrar_sem_verificar` em `crates/app/src/comandos/notas.rs`, com `emissor!`, registrado em `main.rs`;
- o botão "Encerrar sem verificar" (`perigo`) em `notas.js` e `configuracoes.js`, com `confirmar` (`ui/js/formularios.js:278`) e o texto do R5;
- "Verificar" também na encerrada;
- o rótulo em `NOME_SITUACAO` (`ui/js/util.js:185`) e o selo em `estilo.css`.

## Alternativas descartadas
| Alternativa | Por que não |
|---|---|
| Coluna `encerrada_em`, com a situação continuando `incerta` | Não recria a tabela, mas toda consulta por `incerta` (pendentes, exclusão de empresa, substituição, reconciliação) teria de excluir a coluna, e é fácil esquecer uma. |
| Liberar a DPS para reenvio (situação `rejeitada`) | Contraria a regra da auditoria: nenhum caminho libera DPS sem prova da Sefin. Se a Sefin autorizou, o reenvio gera E0014 ou uma nota fora do sistema. |
| Conferir a validade em `Emissor::conectar` | Bloquearia cancelamento e eventos, que estão fora do escopo. |
| Ler a validade do `.pfx` pelo cofre (`certificado_ativo`) | Decifra o pfx a cada DPS na abertura. As datas já estão no banco. |
| Editar `ajustes/dps_unica_por_ambiente.sql` | Bancos que já rodaram esse ajuste não o rodam de novo. |
| Criar o filtro de situações na lista de notas | A lista só filtra por mês. Criar o filtro amplia o escopo; a encerrada aparece com selo próprio. |

## Mudanças
| Módulo / arquivo | Mudança | Requisitos |
|---|---|---|
| `nfse-db/src/dps.rs` | `SituacaoDps::Encerrada`, `encerrar_sem_verificar`, `registrar_autorizacao` aceita `encerrada` | R4, R6, R7, R8 |
| `nfse-db/src/ajustes.rs`, `ajustes/dps_situacao_encerrada.sql` | Recria `dps` com o `CHECK` novo | R6 |
| `nfse-db/src/empresas.rs` | `validade_certificado` | R1, R3, R9 |
| `nfse-emissor/src/lib.rs` | `certificado_vencido`, regra em `validar_com` | R9 |
| `nfse-emissor/src/reconciliacao.rs` | `Pendentes` em `preparar_pendentes`, conferência em `reconciliar`, `encerrar_sem_verificar`, `Encerrada` em `reconciliar_com` | R1, R2, R3, R4, R7 |
| `app/src/comandos/cofre.rs` | Linhas das empresas puladas no aviso da abertura | R2 |
| `app/src/comandos/notas.rs`, `main.rs` | Comando `encerrar_sem_verificar` | R4 |
| `app/ui/js/notas.js`, `configuracoes.js`, `util.js`, `estilo.css` | Botão, confirmação, Verificar na encerrada, selo | R3, R5, R6, R7 |
| `docs/decisoes/0020-…md`, `docs/fiscal.md`, `CHANGELOG.md` | Decisão, regra, linha do changelog | — |

## Contratos alterados
- **Banco:** a situação nova `encerrada` no `CHECK` da tabela `dps`, por ajuste idempotente, sem migração nova. Bancos existentes abrem e recebem o ajuste. Uma versão anterior do app que ler uma DPS `encerrada` falha no `FromStr` (`DadoInvalido`), então não há volta de versão depois de encerrar alguma DPS. A versão sobe em minor.
- **`Emissor::preparar_pendentes`:** devolve `Pendentes` em vez de `Vec<i64>`. Só o app o chama.
- **IPC:** comando novo `encerrar_sem_verificar({ dpsId })`. `reconciliar` passa a aceitar a encerrada.
- **XML da DPS:** sem mudança.

## Estratégia de teste
| Requisito / CA | Tipo de teste | Onde |
|---|---|---|
| R6 (ajuste) | integração com banco no formato antigo; idempotência; banco novo aceita `encerrada` | `nfse-db/src/ajustes.rs` |
| R1 / CA1 | duas empresas, uma vencida; `SefinSimulada` com uma consulta só | `nfse-emissor/src/testes.rs` |
| R2 / CA2 | duas DPS da empresa vencida → uma `EmpresaPulada` com 2 e 10/11/2026 | `nfse-emissor/src/testes.rs` |
| R3 / CA3 | `reconciliar` com roteiro vazio → erro com a data, sem conexão | `nfse-emissor/src/testes.rs` |
| R4, R6 / CA4 | encerrada fora de `dps_pendentes`; a próxima reserva usa o número seguinte | `nfse-db/src/dps.rs` |
| R4 / CA5 | `enviando` dentro da janela é recusada | `nfse-emissor/src/testes.rs` |
| R4 / CA6, CA7 | autorizada/rejeitada e `chave_recebida` recusadas, sem mudança | `nfse-db/src/dps.rs` |
| R7 / CA8, CA9 | encerrada + nota na Sefin → `autorizada`; encerrada + E2404 → continua `encerrada` | `nfse-emissor/src/testes.rs` |
| R8 / CA10 | registro `dps_encerrada_sem_verificar` na `auditoria` | `nfse-db/src/dps.rs` |
| R9 / CA11 | validação falha com a data, `proximo_numero` igual, Sefin não chamada; caso com `valido_de` futuro | `nfse-emissor/src/testes.rs` |
| R5 / CA12 | conferência manual no app (o usuário, com cópia do banco) | — |

O vencimento é simulado com `UPDATE certificado SET valido_ate = ?`, como em `empresas.rs:657-662`. Os testes de XSD existentes continuam passando, já que o XML não muda.

## Riscos e mitigação
- **Recriar a tabela `dps` em bancos reais.** Mitigação: transação, `foreign_key_check` antes do commit e teste com um banco no formato antigo e com eventos; o teste manual usa uma cópia do banco.
- **Corrida entre encerrar e verificar.** Mitigação: as duas transições são `UPDATE` condicionais à situação atual, e a segunda falha sem alterar nada.
- **Conflito com a branch `feat/0007`** (`validar_com`, `CHANGELOG.md`). Mitigação: ADR com número 0020 e nenhuma migração nova.

## Rollback
Antes de qualquer DPS ser encerrada, basta reverter os commits: o `CHECK` mais largo não atrapalha o código anterior. Depois de encerrar, a volta exige trocar as DPS `encerrada` para `incerta` com o banco aberto pela versão nova, e só então voltar de versão.

## Decisões que viram ADR
- → ADR 0020: encerrar DPS incerta sem prova da Sefin. É uma exceção à regra da auditoria fase 2 que encerra a verificação, mas não libera o número nem o reenvio.
