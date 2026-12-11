# 0005 — Plano técnico

- **Spec:** [spec.md](spec.md)
- **Status:** aprovado

## Abordagem
O certificado do escritório fica numa tabela própria. Cada empresa ganha a escolha `certificado_usado` (próprio ou do escritório), e um só ponto do emissor, `Emissor::conectar` (`crates/nfse-emissor/src/lib.rs:325`), resolve essa escolha. O certificado próprio passa a aceitar também o e-CPF. A validade, a validação antes da emissão e a orientação da E0718 seguem o certificado escolhido.

**nfse-cert: documento do titular.**
- `InfoCertificado` ganha `cpf: Option<Cpf>`, lido do otherName ICP-Brasil 2.16.76.1.3.1: posições 8..19, depois da data de nascimento. Fica no mesmo laço de `de_der` (`crates/nfse-cert/src/lib.rs:77-95`), e o CPF malformado ou com dígito inválido fica `None`.
- `inscricao() -> Option<Inscricao>` devolve o CNPJ se houver, senão o CPF. Usa o `nfse_core::Inscricao` (`crates/nfse-core/src/dps.rs:20`), sem enum paralelo. `pertence_a` não muda.
- O gerador de `.pfx` de teste, atrás da feature `teste`, cria e-CNPJ ou e-CPF com validade e Client Authentication escolhidos:
  - chave RSA do crate `rsa`;
  - certificado pelo builder do `x509-cert` (feature `builder`);
  - `.pfx` por `p12_keystore::KeyStore::writer`.

  Assim os testes nunca usam um certificado real (Restrições da spec).

**nfse-db: esquema.** A migração `0012_certificado_escritorio.sql`, em CRLF, não mexe na tabela `dps`:
- cria `certificado_escritorio`, com as colunas de `certificado` sem `empresa_id` e com `documento`, `UNIQUE (thumbprint)` e um índice único parcial `WHERE ativo = 1` (um ativo, histórico mantido);
- acrescenta `empresa.certificado_usado TEXT NOT NULL DEFAULT 'proprio'`, com `CHECK` em `proprio`/`escritorio`;
- acrescenta `certificado.documento TEXT`; nas linhas antigas fica `NULL`, que é e-CNPJ, o único tipo aceito até aqui.

**nfse-db: certificados.** Tudo em `crates/nfse-db/src/empresas.rs`, no padrão de `importar_certificado` (`:405-466`):
- `CertificadoUsado { Proprio, Escritorio }` com `como_texto()`/`FromStr`, e `Empresa::certificado_usado`.
- `conferir_certificado(&InfoCertificado)` reúne o que as duas importações conferem: Client Authentication e validade, com as mensagens atuais, e a recusa do certificado sem CNPJ e sem CPF.
- `importar_certificado` aceita o e-CPF:
  - o e-CNPJ continua exigindo `pertence_a`;
  - a função grava `documento` e devolve `CertificadoImportado { info, avisos }`;
  - o aviso diz que o app não confere o vínculo nem a procuração do CPF.
- O escritório tem quatro funções:
  - `importar_certificado_escritorio`: contexto do cofre `certificado:escritorio:{thumbprint}:{parte}`, aviso quando o documento muda, auditoria `certificado_escritorio_importado`;
  - `certificado_escritorio_ativo(cofre)`;
  - `certificado_escritorio_resumo()`: titular, documento, validade e quantas empresas o usam;
  - `remover_certificado_escritorio()`: marca `ativo = 0` e recusa, listando as empresas, se alguma o usa.
- `definir_certificado_usado(empresa_id, CertificadoUsado)` recusa "escritório" sem certificado cadastrado e audita `certificado_usado_alterado` na mesma transação.
- **O ponto único da escolha:**
  - `certificado_escolhido(cofre, empresa_id) -> (CertificadoA1, CertificadoUsado)`;
  - `validade_certificado_escolhido(empresa_id)`, sem o cofre, que substitui `validade_certificado` nos usos da 0008.
- `certificados_vencendo` inclui o do escritório, com `usado_por`. `VencimentoCertificado.empresa_id` passa a `Option<i64>`.
- `auditar_em` (`crates/nfse-db/src/lib.rs:195`) recebe `empresa_id: impl Into<Option<i64>>`; as chamadas atuais continuam iguais.

**nfse-emissor.** Módulo novo, `src/certificado.rs`:
- `Assinante { Escritorio, ProprioCnpj, ProprioCpf }`, deduzido de `(CertificadoUsado, info)`;
- `orientacao_e0718(Assinante)`;
- `CertificadoForaDaValidade`, trazido de `lib.rs`, agora com a origem, para a mensagem dizer "do escritório".

Mudanças no emissor:
- `conectar` chama `certificado_escolhido`. Emissão, cancelamento (`cancelamento.rs:30,106`), `reconciliar` (`reconciliacao.rs:68`) e `ajustar_numeracao_pela_sefin` (`:198`) já passam por ele.
- `mensagem_rejeicao(erros, Assinante)` (`lib.rs:187`) troca a orientação estática pela do assinante quando o código é E0718. É chamada em `desfecho` e em `cancelamento.rs:52`.
- `validar_com` (`lib.rs:451-457`) confere a falta e a validade do certificado escolhido. Sem certificado do escritório, a mensagem manda cadastrá-lo em Configurações.
- `certificado_fora_da_validade`, `reconciliar` e `preparar_pendentes` (`reconciliacao.rs:58,169`) usam a validade do escolhido.

O XML não muda, e o `CNPJAutor` continua sendo o CNPJ da empresa.

**app.**
- **Comandos.** O arquivo novo `comandos/escritorio.rs` tem:
  - `obter_certificado_escritorio`;
  - `importar_certificado_escritorio`, com `emissor!`;
  - `remover_certificado_escritorio`.

  Em `comandos/empresas.rs` entra `definir_certificado_usado`. Todos ficam registrados no `generate_handler!` com o caminho completo.
- **DTOs.**
  - `importar_certificado` devolve os avisos.
  - `EmpresaDto` ganha `certificado_usado`, e o campo `certificado` passa a ser o **em uso**, com origem, documento e a marca experimental. Assim o cabeçalho (`ui/js/navegacao.js:129`) e a coluna de Empresas leem o mesmo campo.
  - `VencimentoDto` ganha `usado_por`.
- **Configurações.** O cartão "Certificado do escritório (procuração)" leva o selo experimental e a dica do R9. Mostra titular, documento, validade e o número de empresas que o usam, com os botões Importar/Trocar e Remover. Reaproveita `#dlg-certificado` (`importarCertificado(null)`).
- **Empresas.**
  - No diálogo Editar entra o campo "Certificado usado", com selo e dica, salvo por `definir_certificado_usado` quando muda. O erro aparece junto do campo.
  - A coluna Certificado mostra os selos "Do escritório" e "e-CPF · experimental".
- **Alertas.** `ui/js/trava.js:127` e a lista em Configurações mostram "Certificado do escritório (usado por N empresas)".

## Alternativas descartadas
| Alternativa | Por que não |
|---|---|
| Certificado do escritório na tabela `certificado` com `empresa_id` nulo | `empresa_id NOT NULL` e `UNIQUE (empresa_id, thumbprint)` exigiriam recriar a tabela, e cada consulta por empresa teria um caso especial. |
| Orientação da E0718 fixa em `nfse_nacional::mensagens` | O texto depende do certificado usado (CA10, CA10b), e só o emissor sabe qual foi. |
| Escolha "próprio/escritório" no diálogo de importação | Esse diálogo exige arquivo. A escolha é cadastro da empresa, como o ambiente. |
| `.pfx` de e-CPF versionado como fixture | A spec pede certificado gerado no teste. O gerador também cobre o vencido e o sem Client Authentication. |
| Trocar para o certificado próprio sozinho depois de uma E0718 | Fora de escopo; uma rejeição não autoriza um segundo envio. |

## Mudanças
| Módulo / arquivo | Mudança | Requisitos |
|---|---|---|
| `nfse-cert/src/lib.rs`, `Cargo.toml` | `cpf`, `inscricao()`, gerador de `.pfx` (feature `teste`) | R1, R11 |
| `nfse-db/migrations/0012_certificado_escritorio.sql` | Tabela `certificado_escritorio`, `empresa.certificado_usado`, `certificado.documento` | R1, R2, R11 |
| `nfse-db/src/empresas.rs`, `lib.rs` | `CertificadoUsado`, conferência comum, e-CPF próprio, funções do escritório, escolha, vencimentos, `auditar_em` | R1–R3, R5, R7, R8, R10–R12 |
| `nfse-emissor/src/certificado.rs`, `lib.rs`, `reconciliacao.rs`, `cancelamento.rs` | `Assinante`, E0718, `conectar` e validade pelo escolhido | R4–R6, R12 |
| `app/src/comandos/escritorio.rs`, `empresas.rs`, `main.rs` | Comandos novos e DTOs | R1–R3, R7, R10, R11 |
| `app/ui/index.html`, `js/configuracoes.js`, `empresas.js`, `navegacao.js`, `trava.js`, `estilo.css` | Cartão do escritório, opção na empresa, selos, alertas | R1–R3, R7, R9–R11 |
| `docs/decisoes/0021-…md`, `docs/fiscal.md`, `docs/escopo.md`, `docs/arquitetura.md`, `CHANGELOG.md` | Decisão, regras, escopo, fluxo, changelog | — |

## Contratos alterados
- **Banco:** migração 0012, com tabela nova e colunas em `empresa` e `certificado`. Bancos existentes migram ao abrir; as empresas ficam em "próprio" e emitem como antes. Uma versão anterior do app não abre o banco migrado, então a versão sobe em minor.
- **`nfse-db`:** `importar_certificado` devolve `CertificadoImportado`; `VencimentoCertificado.empresa_id` passa a `Option<i64>`.
- **IPC:** comandos novos `obter_certificado_escritorio`, `importar_certificado_escritorio({ pfx, senha })`, `remover_certificado_escritorio`, `definir_certificado_usado({ empresaId, usado })`. `EmpresaDto` e `VencimentoDto` ganham campos.
- **XML da DPS e dos eventos:** sem mudança.

## Estratégia de teste
| Requisito / CA | Tipo de teste | Onde |
|---|---|---|
| R1, R11 (leitura) | e-CPF gerado lido com CPF; CPF malformado vira `None`; e-CNPJ inalterado | `nfse-cert/src/lib.rs` |
| R2 / CA4 | banco com empresas antes da 0012 fica em "próprio" | `nfse-db/src/empresas.rs` |
| R11 / CA15, CA16, CA17 | importação de e-CPF com aviso; e-CNPJ de outra raiz recusado; sem documento recusado | `nfse-db/src/empresas.rs` |
| R1 / CA1, CA1b, CA2, CA3 | escritório e-CNPJ e e-CPF aceitos; vencido, sem Client Auth e senha errada com as mesmas mensagens; outra senha mestra não decifra | `nfse-db/src/empresas.rs` |
| R3 / CA5 | mudar para "escritório" sem certificado é recusado | `nfse-db/src/empresas.rs` |
| R7 / CA11 | escritório vencendo em 10 dias, usado por 3 empresas | `nfse-db/src/empresas.rs` |
| R8 / CA12 | registros na `auditoria` | `nfse-db/src/empresas.rs` |
| R10 / CA13 | remoção recusada lista a empresa | `nfse-db/src/empresas.rs` |
| R4 / CA6, CA7 | `SefinSimulada` registra o thumbprint em emitir, consultar DPS, consultar nota e cancelar; assinatura da DPS conferida pelo certificado | `nfse-emissor/src/testes.rs` |
| R5 / CA8, CA8b | validação pelo escolhido; número não reservado | `nfse-emissor/src/testes.rs` |
| R6 / CA9, CA10, CA10b | E0718 por assinante, sem segundo envio | `nfse-emissor/src/testes.rs` |
| R12 / CA18 | abertura consulta só a DPS da empresa com o certificado escolhido válido | `nfse-emissor/src/testes.rs` |
| CA14 | DPS assinada pelo escritório (e-CNPJ e e-CPF) e pelo e-CPF próprio passa no XSD NT 004 e NT 009 (`xmllint`, `#[ignore]` como `nfse-xml/src/dps.rs:558`) | `nfse-xml/src/dps.rs` |
| R9 / CA19 | conferência manual no app (o usuário, com cópia do banco) | — |

## Riscos e mitigação
- **Gerador de certificado:** o builder do `x509-cert` pode não montar o otherName ICP-Brasil. Mitigação: montar a extensão SAN com `der`; tudo fica em dependência de teste.
- **`GET /dps/{id}` e `CNPJAutor` com procuração ou e-CPF não confirmados.** Mitigação: a DPS continua `incerta` em qualquer resposta que não seja 404 com E2404 (`resultado_consulta_dps`), e a marca experimental fica até o teste real do usuário (R9, regra Produção).
- **O certificado do escritório dá acesso a várias empresas.** Mitigação: fica no mesmo cofre, com contexto de AAD próprio, e nunca entra em log nem na exportação `.nfemp`.

## Rollback
Antes de uma release, reverter os commits. Depois de uma release, a volta de versão exige restaurar um backup anterior à migração 0012.

## Decisões que viram ADR
- → ADR 0021: um só certificado do escritório, escolha explícita por empresa, sem troca automática; e-CPF aceito como certificado próprio sem conferir o vínculo.
