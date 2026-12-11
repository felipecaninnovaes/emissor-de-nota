# 0009 — Plano técnico

- **Spec:** [spec.md](spec.md)
- **Status:** aprovado

## Abordagem
**Questões em aberto da spec, resolvidas aqui.**
- **DANFSe:** o PDF já tem o quadro "DESTINATÁRIO DA OPERAÇÃO" (`crates/nfse-pdf/src/lib.rs:543`). Só que lê o `dest` apenas dentro de `IBSCBS` (`crates/nfse-pdf/src/dados.rs:785`), a posição da NT 004. Passa a ler também `infDPS/dest`, a posição da NT 009.
- **`indDest` = 1 sem `dest`:** deixa de ser possível. O `IbsCbs::destinatario_diferente_do_tomador` não tem tela e é sempre `false` nos dados gravados, então ele sai do modelo. O serde ignora o campo em JSON antigo, porque nenhum tipo usa `deny_unknown_fields`. O `indDest` passa a ser derivado do beneficiário.
- **Acentos no CSV:** o arquivo continua ASCII (R11).

**Destinatário na DPS.** Entra `Dps::destinatario: Option<Destinatario { cpf: Cpf, nome: String }>` em `crates/nfse-core/src/modelo.rs`, com `#[serde(default, skip_serializing_if = "Option::is_none")]` como os outros opcionais do `Dps`. Ele vai no `modelo_json` sem migração.
- **XML:** `indicador_destinatario` (`crates/nfse-xml/src/dps.rs:83`) passa a ser `dps.destinatario.is_some()`. O grupo `dest` (`CPF`, `xNome`) é gerado logo depois de `indDest`, nos dois pontos que já existem:
  - `dps.rs:150`: NT 009, em `infDPS`, entre `toma` e `serv`;
  - `dps.rs:288`: NT 004, dentro de `IBSCBS`.
  O tipo `TCRTCInfoDest` é o mesmo nos XSD `v1.01-prodrest-20260727` e `v1.01-prodrest-20261124`.
- **Regras do R5:** vão em `Dps::validar` (`modelo.rs:511`), com caminho `destinatario.*`. São estas:
  - nome com 1 a 150 caracteres (`TSDesc150`);
  - CPF diferente do CPF do tomador;
  - nota com tomador;
  - no leiaute NT 004, com o grupo `IBSCBS`.
  O `Emissor::validar_com` (`crates/nfse-emissor/src/lib.rs:388`) já as expõe pelo `gerar_dps` → `dps_invalida`, antes de reservar número, e a prévia as mostra.
- **CPF digitado:** chega como texto (`BeneficiarioPedido`) e é convertido em `Cpf` no `validar_com`. CPF inválido vira regra de validação, não erro de IPC.

**Regras do Receita Saúde.** Ficam num módulo novo, `crates/nfse-core/src/receita_saude.rs`, sem banco nem arquivo:
- `Ocupacao`: enum dos 6 códigos, com `como_texto`, `FromStr` e rótulo para a tela.
- `ReceitaSaude { cpf_titular: Cpf, ocupacao: Ocupacao, registro: Option<String> }` e `ReceitaSaude::de_campos(cpf, ocupacao, registro) -> Result<Option<Self>, Vec<(campo, motivo)>>`:
  - os três vazios dão `None`;
  - CPF e ocupação vão juntos;
  - CPF com dígito verificador válido;
  - registro com até 15 caracteres.
  É a única conferência do R1. A interface mostra o erro junto do campo.
- `LinhaReceitaSaude` e `linha_csv()`, com os 16 campos do R10 e CRLF no fim.
- `descricao_limpa()`: sem acento (o resto do não-ASCII sai), sem `;`, sem quebras de linha, com espaços colapsados e cortada em 255 caracteres (R11).
- `valor_csv()`: vírgula decimal, sem separador de milhar. Recusa zero e valor acima de `99999999999,99`.
- `dividir_em_arquivos()`: agrupa por ano da data do pagamento, ordena por data e número e divide em partes de 1000 linhas. Dá o nome do R15.
- O `sem_acento` que preserva maiúsculas entra em `nfse_core::texto`, ao lado de `sem_acento_minusculo` (`crates/nfse-core/src/texto.rs:4`), e não é copiado.

**Banco.**
- **Migração `0012_receita_saude.sql`** (CRLF):
  - `empresa`: `rs_cpf_titular`, `rs_ocupacao`, `rs_registro`;
  - `recorrencia`: `beneficiario_json`.
  Banco antigo recebe as colunas vazias.
- **Empresa:** `NovaEmpresa` e `Empresa` ganham `receita_saude: Option<ReceitaSaude>`. Mudam junto `SELECT_EMPRESA`, `empresa_de`, `cadastrar_empresa` e `atualizar_empresa` (`crates/nfse-db/src/empresas.rs`).
- **Colunas novas em `dps`:** vão em `crates/nfse-db/src/ajustes.rs`, e não em migração, porque `dps_situacao_encerrada` recria a tabela num banco novo. Entram depois de `dps_servico_id`, no padrão de `dps_chave_recebida` (`ajustes.rs:46`):
  - `pago_em`: `AAAA-MM-DD`;
  - `receita_saude_exportada_em`: `agora()`.
  A data efetiva do pagamento é `COALESCE(pago_em, substr(json_extract(modelo_json, '$.emissao'), 1, 10))`, a data local do `dhEmi`. Assim a nota anterior à versão sai com a data de emissão.
- **Funções novas:**
  - `registrar_pagamento(dps_id, data)`;
  - `definir_data_pagamento(nfse_id, data)`: só para nota autorizada; não toca `nfse.xml` nem `xml_sha256`;
  - `beneficiarios_anteriores(empresa_id, documento)`: DPS da empresa com `destinatario`, filtradas em Rust pelo documento do tomador, sem repetir CPF (R6);
  - `notas_receita_saude(empresa_id, de, ate)`;
  - `marcar_exportadas_receita_saude(dps_ids)`: numa transação, com `auditar_em` que só leva a quantidade, sem CPF.
- **Recorrência:** `Recorrencia.beneficiario` em `beneficiario_json`.
- **Exportação de empresas (R16):** `EmpresaExportada.receita_saude` e `RecorrenciaExportada.beneficiario` em `crates/nfse-db/src/transferencia.rs`, com `#[serde(default)]`, como `chave_pix` e `imoveis`. O backup é `VACUUM INTO` (`backup.rs:75`) e já leva tudo.

**Emissão.**
- `PedidoEmissao` (`lib.rs:112`) ganha `beneficiario: Option<BeneficiarioPedido>` e `data_pagamento: Option<NaiveDate>`.
- `montar_dps` (`montagem.rs:395`) preenche `destinatario`.
- `validar_com` acrescenta duas regras:
  - CPF do beneficiário inválido;
  - data do pagamento em empresa sem Receita Saúde, para que a planilha não a ignore em silêncio.
- **Gravação do `pago_em`:** em `emitir`, no bloco `preparo` (`lib.rs:551`), ao lado de `registrar_servico_da_dps` e antes do envio, só na empresa de saúde. A data é, nesta ordem:
  1. a do pedido;
  2. na substituição, o `pago_em` efetivo da nota original;
  3. a data de emissão.
- **Recorrência:** `emitir_recorrencia` repassa o beneficiário (CA15).
- **Refazer e substituir:** trazem o beneficiário e a data, porque têm o mesmo tomador. A cópia não traz, como diz a spec.
- **Planilha:** `Coluna` (`planilha.rs:15`) ganha `CpfBeneficiario`, `NomeBeneficiario` e `DataPagamento`, com sinônimos. `ItemImportado` leva os três. O `importacao::resolver` acusa CPF ou data inválidos na linha (CA14), e o `validar_importado` confere o resto pela mesma validação.
- **Exportação:** módulo novo `crates/nfse-emissor/src/receita_saude.rs`, com duas funções.
  - `previa(empresa_ids, de, ate, incluir_exportadas)` devolve, por empresa:
    - os arquivos, com nome, linhas e total;
    - as notas de fora, com o motivo do R9: cancelada, substituída, Homologação, sem tomador, tomador CNPJ, valor zero e acima do teto;
    - as já exportadas, que entram só com a opção e então trazem o aviso de duplicidade;
    - as exportadas e depois canceladas ou substituídas (R14).
    O valor de cada linha é `vServ − vDescIncond`, do `modelo_json` (R10).
  - `exportar(.., pasta, sobrescrever)`:
    - refaz a prévia;
    - sem `sobrescrever`, devolve os nomes que já existem na pasta, sem gravar nada (CA20);
    - grava cada arquivo com `arquivo::gravar` (`crates/nfse-emissor/src/arquivo.rs:48`: temporário e rename);
    - só depois de todos gravados chama `marcar_exportadas_receita_saude` (CA8).

**App.**
- **Comandos novos** em `crates/app/src/comandos/receita_saude.rs`, com `exigir_cofre`/`emissor!` e registrados no `generate_handler!` de `main.rs` com o caminho completo:
  - `ocupacoes_receita_saude`;
  - `beneficiarios_anteriores`;
  - `definir_data_pagamento`;
  - `previa_receita_saude`;
  - `exportar_receita_saude`.
- **DTOs que mudam:** `PedidoDto` (`emissao.rs:16`), o DTO da empresa, `NotaDto` (`notas.rs:17`), os da recorrência e o da planilha.
- **Interface** (sem estilo em linha; `chamar`):
  - **Empresa** (`empresas.js` e `index.html`): seção "Receita Saúde" com CPF do titular, ocupação (lista vinda do backend) e registro profissional. O erro `receita_saude.<campo>: …` aparece junto do campo, como faz `erroNoCampo` (`ui/js/imoveis.js:249`).
  - **Emitir** (`emitir.js`): bloco "Beneficiário e pagamento", só na empresa de saúde (CA16). Ao escolher o tomador (`escolherTomador`, `emitir.js:240`), um `<datalist>` sugere os beneficiários anteriores. Os erros `destinatario.*` da prévia marcam o campo.
  - **Recorrentes e planilha:** beneficiário na recorrência (`recorrentes.js`); colunas novas no modelo da planilha.
  - **Notas** (`notas.js`):
    - ação "Data do pagamento" na nota autorizada de empresa de saúde;
    - botão "Receita Saúde" na barra, que abre o diálogo do módulo novo `ui/js/receita_saude.js`.
    O diálogo tem empresas de saúde, período, pasta, "incluir já exportadas", prévia e confirmação de sobrescrita. A pasta vem de `escolher_pasta`, que só preenche o campo.

## Alternativas descartadas
| Alternativa | Por que não |
|---|---|
| Manter `destinatario_diferente_do_tomador` e acrescentar o `dest` ao lado | Permite `indDest` = 1 sem `dest` e dois campos que podem discordar. O bool não tem tela nem dado gravado com `true`. |
| `dest` dentro de `IbsCbs` | Na NT 009 o `dest` é filho de `infDPS` e vale sem `IBSCBS` (optante do Simples até 2026). |
| Data do pagamento no `Dps` (modelo_json) | O `Dps` é o modelo do XML. A data muda depois da autorização (R7) e não pode mexer no documento gravado. |
| Data do pagamento e marca de exportação na tabela `nfse` | A data é informada na emissão, antes de a NFS-e existir, e a regra do projeto já põe as colunas novas da DPS nos ajustes. |
| Tabela de beneficiários por tomador | A spec deixa o cadastro de dependentes de fora. As notas anteriores bastam para a sugestão. |
| Gravar `pago_em` sempre (também sem Receita Saúde) | A data não tem uso fora da exportação, e a planilha de empresa comum a ignoraria em silêncio. |
| Exportação numa tela própria ou em Configurações | Escolha do usuário: botão em Notas emitidas, onde as notas já estão. |

## Mudanças
| Módulo / arquivo | Mudança | Requisitos |
|---|---|---|
| `nfse-core/src/modelo.rs` | `Destinatario`, `Dps::destinatario`, fim de `IbsCbs::destinatario_diferente_do_tomador`, regras em `Dps::validar` | R4, R5 |
| `nfse-core/src/receita_saude.rs` (novo), `texto.rs` | ocupações, `ReceitaSaude::de_campos`, linha CSV, limpeza da descrição, partes e nomes | R1, R10, R11, R15 |
| `nfse-xml/src/dps.rs` | `indDest` derivado e grupo `dest` nos dois leiautes | R4 |
| `nfse-pdf/src/dados.rs` | destinatário lido em `infDPS/dest` ou `IBSCBS/dest` | R4 |
| `nfse-db/migrations/0012_receita_saude.sql` (novo) | colunas da empresa e da recorrência | R1, R3 |
| `nfse-db/src/ajustes.rs` | `dps.pago_em`, `dps.receita_saude_exportada_em` | R7, R12 |
| `nfse-db/src/empresas.rs`, `recorrencias.rs`, `dps.rs`, `transferencia.rs` | Receita Saúde da empresa, beneficiário na recorrência, pagamento, sugestões, consulta e marca da exportação, pacote de empresas | R1–R3, R6, R7, R12, R16 |
| `nfse-emissor/src/lib.rs`, `montagem.rs`, `importacao.rs`, `planilha.rs`, `substituicao.rs`/`copia.rs` | pedido com beneficiário e data, regras, `pago_em` na emissão, planilha, refazer e substituir | R3, R5, R7 |
| `nfse-emissor/src/receita_saude.rs` (novo) | prévia e exportação | R8, R9, R12–R15 |
| `app/src/comandos/receita_saude.rs` (novo), `emissao.rs`, `empresas.rs`, `notas.rs`, `recorrencias.rs`, `planilha.rs`, `main.rs` | comandos e DTOs | R1–R3, R6–R8, R12–R15 |
| `app/ui/index.html`, `ui/js/empresas.js`, `emitir.js`, `recorrentes.js`, `planilha.js`, `notas.js`, `receita_saude.js` (novo), `estilo.css` | telas | R1–R3, R6–R8, R12–R15 |
| `docs/fiscal.md`, `docs/arquitetura.md`, `CHANGELOG.md`, doc de uso | documentação | — |

## Contratos alterados
- **XML da DPS:** `dest` novo e opcional. Sem beneficiário, o XML é byte a byte o de hoje (invariante, CA10).
- **JSON do `Dps`** (`modelo_json`, tributação do serviço): o campo `destinatario_diferente_do_tomador` deixa de ser lido e escrito. JSON antigo continua legível; `destinatario` é opcional.
- **Banco:** migração 0012 (versão minor no próximo release) e duas colunas novas em `dps` pelos ajustes.
- **Pacote de empresas (`.nfemp`):** campos novos com `serde(default)`. O arquivo antigo é lido pela versão nova; a versão antiga ignora os campos novos.
- **IPC:** comandos novos. `PedidoDto` e os DTOs de empresa, nota, recorrência e planilha ganham campos opcionais.
- **Arquivo novo para o usuário:** `receita-saude-<CNPJ>-<ano>[-parte-<N>].csv`, ASCII, `;`, CRLF, sem cabeçalho.

## Estratégia de teste
| Requisito / CA | Tipo de teste | Onde |
|---|---|---|
| R10, R11 / CA1–CA4 | unitário | `nfse-core::receita_saude::testes` |
| R8, R15 / CA5 | unitário (partes e nomes) e integração (arquivos gravados) | `nfse-core::receita_saude`, `nfse-emissor::receita_saude` |
| R9 / CA6 | integração com banco em memória | `nfse-emissor::receita_saude` |
| R12, R13 / CA7 | integração | `nfse-emissor::receita_saude` |
| R13 / CA8 | integração, pasta que não aceita gravação | `nfse-emissor::receita_saude` |
| R4 / CA9 | XML validado no XSD com `xmllint`, nos dois leiautes | `nfse-xml::dps::testes` |
| R4 / CA10 | XML igual ao de hoje | `nfse-xml::dps::testes` |
| R4 (DANFSe) | destinatário na NT 009 | `nfse-pdf::testes` |
| R5 / CA11 | unitário (`Dps::validar`) e integração (nenhum número reservado) | `nfse-core::modelo`, `nfse-emissor::testes` |
| R6 / CA12 | integração | `nfse-db::dps::testes` |
| R7 / CA13 | integração (data padrão; alteração sem mudar XML e SHA; exportação com a data nova) | `nfse-emissor::testes`, `nfse-db::dps::testes` |
| R3 / CA14 | integração da planilha | `nfse-emissor::importacao` |
| R3 / CA15 | integração | `nfse-emissor::testes` |
| R1, R2 / CA16 | conferência no app (`just run`) | — |
| R1 / CA17 | unitário e banco | `nfse-core::receita_saude`, `nfse-db::empresas::testes` |
| R16 / CA18 | exporta e importa em banco novo | `nfse-db::transferencia::testes` |
| R14 / CA19 | integração | `nfse-emissor::receita_saude` |
| R15 / CA20 | integração (arquivo existente sem `sobrescrever`) | `nfse-emissor::receita_saude` |
| Ajustes do banco | banco antigo e novo, idempotente | `nfse-db::ajustes::testes` |

## Riscos e mitigação
- **Remover o bool do `IbsCbs` mexe em testes e fixtures** (cerca de 15 lugares pelo grep). A mitigação é trocar tudo na mesma tarefa (T2), com `just check`.
- **A Sefin pode ter regra própria para `dest`** que o XSD não mostra (por exemplo, `dest` na NT 009 sem `IBSCBS`). Só se descobre na primeira emissão real, que é do usuário (regra Produção). O código de rejeição, se houver, entra num commit de correção.
- **Falha no meio da exportação:** os arquivos gravados antes da falha ficam na pasta, sem nota marcada. A próxima exportação refaz e pede confirmação para sobrescrever.
- **Dado de paciente (LGPD):** CPF e nome do beneficiário não vão em `tracing`, auditoria nem mensagem de erro genérica. As mensagens de validação citam o campo, não o valor.
- **Desempenho da prévia (alguns milhares de notas):** uma consulta por empresa e o `modelo_json` lido uma vez por nota. A conferência é no teste do CA5 (2.053 notas).

## Rollback
- **Interface:** reverter os commits da interface esconde a funcionalidade. As colunas novas ficam, opcionais e sem efeito.
- **Volta de versão do app:** não é possível depois da migração 0012. O `sqlx::migrate!` (`crates/nfse-db/src/lib.rs:102`) recusa um banco com migração que ele não conhece. O caminho é corrigir para a frente ou restaurar o backup anterior à atualização, como nas migrações anteriores.
- **Notas emitidas com `dest`:** são documentos fiscais e não se desfazem.

## Decisões que viram ADR
- → ADR 0021: destinatário (beneficiário) no modelo da DPS com `indDest` derivado, e data do pagamento e marca de exportação só no banco, fora do XML.
