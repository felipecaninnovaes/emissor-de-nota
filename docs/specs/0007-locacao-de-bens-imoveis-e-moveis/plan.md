# 0007 — Plano técnico

- **Spec:** [spec.md](spec.md)
- **Status:** aprovado

## Abordagem

**Modelo (`nfse-core`).** Um módulo novo, `crates/nfse-core/src/locacao.rs`, com os tipos da nota de locação:
- `Imovel` tem `id_cadastro: Option<i64>`, que fica fora do XML como `Dps.leiaute` (`modelo.rs:470`), além de `municipio`, `locacao: Locacao` e `unidades: Vec<UnidadeImobiliaria>`.
- `Locacao` tem `copropriedade: Percentual`, `total_operacao: Valor`, os descontos totais e `vencimento_original: Option<NaiveDate>`.
- `UnidadeImobiliaria` tem `inscricao_imobiliaria`, `identificacao: Cib | Endereco(EnderecoImovel)` e `ajustes: Vec<AjusteBc>`.
- `AjusteBc` tem `tipo: TipoAjusteBc` (com `como_texto`/`FromStr`), `descricao` e `valor`.
- `BemMovel` tem `ncm`, `descricao` e `quantidade`.

`IbsCbs` (`modelo.rs:407`) ganha `imovel: Option<Imovel>` e `bens_moveis: Vec<BemMovel>`, com `serde(default, skip_serializing_if)`. Assim o `modelo_json` de outros subitens não muda. `EnderecoImovel` é um tipo próprio, porque no `TCEnderImovel` o `xBairro` é opcional, ao contrário do `EnderecoObra`.

**Correlação do anexo VIII.** É gerada da planilha oficial, no padrão de `class-trib.tsv` e `lista-servicos-nacional.tsv`, e não copiada da tabela-resumo da spec:
- O exemplo `gerar_lista_servicos` passa a aceitar o anexo VIII como segundo argumento. Ele acrescenta 99.03.01–05 e 99.04.01 à lista e grava `dados/correlacao-locacao.tsv` com `cTribNac`, `NBS`, `cIndOp` e `cClassTrib`.
- A planilha é hierárquica: a célula vazia herda a de cima dentro do bloco do `cTribNac`. Se nenhuma linha do bloco tem `cClassTrib` (caso do 99.03.04 e do 99.03.05), a coluna fica vazia e o emissor não confere o `cClassTrib`, só NBS e cIndOp.
- `nfse_core::locacao::tipo_de_locacao(cTribNac)` diz se o subitem é imóvel ou bem móvel. `combinacoes(cTribNac)` devolve as combinações aceitas, que entram na mensagem de erro.

**Regras.** As checagens de R7, R8, R9, R12 e Q3 ficam em `Dps::validar` (`modelo.rs:504`), no padrão de obra (`modelo.rs:598-622`). `Emissor::validar_com` define o leiaute (`nfse-emissor/src/lib.rs:404`) antes de chamar `gerar_dps`, então tudo é recusado antes de reservar número. O `tribISSQN` 4 também é exigido em `Servico::validar` (`nfse-db/src/servicos.rs:106`).

**XML.** Em `nfse-xml/src/dps.rs`, entre `tpEnteGov` (:229) e `valores` (:233), e só quando `nt009`, entram `imovel` (`cMun`, `gLocacao`, `gUnidImob*`) e `bensMoveis*`. A ordem é a do `TCRTCInfoIBSCBS` do XSD `v1.01-prodrest-20261124`. Só a API `Xml` (`campo`/`opcional`) é usada.

**O pedido leva a cópia do imóvel.**
- `PedidoEmissao` (`nfse-emissor/src/lib.rs:111`) ganha `imovel: Option<Imovel>` e `bens_moveis: Vec<BemMovel>`.
- A tela Emitir carrega o cadastro, deixa alterar os ajustes e envia a cópia inteira com `id_cadastro`. `validar_com` confere que o `id_cadastro` é da empresa, como já faz com o serviço.
- `montar_dps` (`montagem.rs:351`) leva o imóvel para `ibs_cbs`. No 99.03, calcula `vServ`, `vDescIncond` e `vDescCond` a partir de `valor` (= `vTotOper`) com `Valor::aplicar` (arredonda meio para cima, Q1).
- Com isso, copiar/refazer (R11) e a imutabilidade da nota autorizada (R14) não precisam de nada a mais.
- Para bloquear a exclusão de um imóvel em uso, a consulta é `json_extract(modelo_json, '$.ibs_cbs.imovel.id_cadastro')`, no padrão de `substituta_em_andamento` (`nfse-db/src/dps.rs:603`).

**Cadastro (`nfse-db`).**
- A migração `0011_imoveis.sql` (CRLF) cria a tabela `imovel`. Colunas: `id`, `empresa_id` (REFERENCES empresa), `descricao`, `municipio`, `copropriedade` (centésimos), `inquilino_pessoa_id` (REFERENCES pessoa, pode ser NULL), `unidades_json`, `ativo` e `criado_em`.
- `imoveis.rs` segue `servicos.rs`:
  - `Imovel::validar` devolve `ErroBanco::Regra`.
  - `gravar_imovel` é genérico no executor, para a importação usar dentro da transação.
  - Funções `salvar_imovel`, `imoveis`, `imovel` e `desativar_imovel`. A exclusão é lógica e recusada com nota em `enviando`/`incerta`.
- `imovel` entra no laço de `excluir_empresa` (`empresas.rs:368`).

**Interface.**
- A tela **Imóveis** segue Tomadores (`tomadores.js` e `#dlg-tomador`), com unidades e ajustes em linhas dinâmicas.
- Na tela Emitir, os blocos `#bloco-imovel` e `#bloco-bens-moveis` aparecem conforme o campo `locacao` que o backend põe no DTO do serviço. O JS não recebe cópia da lista de códigos, ao contrário de `CODIGOS_COM_OBRA`.
- A revisão mostra o total e a parte do locador, vindos do `PreviaDto`.

**Recorrência, planilha e lote (R13).** Recebem a mesma regra: `listar_recorrencias`, `Emissor::emitir_recorrencia` (`lib.rs:713`) e `validar_importado` (`lib.rs:341`). O lote já trata erro item a item.

## Alternativas descartadas
| Alternativa | Por que não |
|---|---|
| O pedido leva só `imovel_id` e os ajustes alterados; o backend monta o resto | Copiar e refazer quebrariam se o cadastro mudasse (unidades renumeradas), e a nota dependeria do cadastro. |
| Tabelas filhas `unidade_imobiliaria` e `ajuste_bc` | As unidades só existem dentro do imóvel. O JSON segue `tributacao_json` e `obra_json` e simplifica exportar e copiar. |
| Coluna ou tabela de ligação `dps → imovel` | Mexer em `dps` passa por `ajustes.rs`, e o `json_extract` já tem precedente. |
| Copiar à mão a tabela-resumo da spec | A planilha tem restrições que o resumo perde: 020102 só com NBS 1.1002.20.00, 200026 só no 99.03.01 e 030101/200048 só com 1.1002.10.00. |
| Lista de subitens de locação no JS | Contraria "regras fiscais só no backend". |

## Mudanças
| Módulo / arquivo | Mudança | Requisitos |
|---|---|---|
| `nfse-core/examples/gerar_lista_servicos.rs`, `dados/lista-servicos-nacional.tsv`, `dados/correlacao-locacao.tsv` | 99.03/99.04 do anexo VIII e a tabela de correlação | R1, R8 |
| `nfse-core/src/locacao.rs`, `modelo.rs` | Tipos, correlação e regras em `Dps::validar` | R7, R8, R9, R12 |
| `nfse-xml/src/dps.rs` | `imovel` e `bensMoveis` na NT 009 | R5, R6 |
| `nfse-emissor/src/lib.rs`, `montagem.rs`, `previa.rs`, `copia.rs`, `importacao.rs` | Pedido, cálculo da copropriedade, prévia, copiar e recusa em recorrência/planilha | R3, R4, R10, R11, R13 |
| `nfse-db/migrations/0011_imoveis.sql`, `src/imoveis.rs`, `servicos.rs`, `empresas.rs`, `transferencia.rs` | Cadastro, `tribISSQN` do serviço, exclusão e exportação | R2, R14, R15 |
| `app/src/comandos/imoveis.rs`, `emissao.rs`, `servicos.rs`, `notas.rs`, `recorrencias.rs`, `main.rs` | Comandos e DTOs | R2, R3, R6, R11, R13 |
| `app/ui/index.html`, `js/imoveis.js`, `emitir.js`, `notas.js`, `navegacao.js`, `app.js` | Tela Imóveis e blocos em Emitir | R2, R3, R6, R9, R10, R11 |
| `nfse-pdf/src/dados.rs` | `gLocacao`, `gUnidImob`, `vCalcAjusteBCLocImoveis`; `inscImobFisc` da NT 009 | R10 |

## Contratos alterados
- **Banco:** migração 0011 (tabela nova). Por isso a versão sobe no mínimo em minor.
- **`modelo_json` da DPS:** os campos novos têm `serde(default)`, então DPS antigas leem sem mudança, e as DPS de outros subitens saem iguais.
- **`.nfemp`:** ganha `imoveis` com `#[serde(default)]`, sem mudar a `VERSAO` (padrão de `chave_pix`).
- **IPC:** os comandos novos `listar_imoveis`, `salvar_imovel` e `desativar_imovel`. `PedidoDto` e `RefazerDto` ganham `imovel` e `bens_moveis`, e o DTO do serviço ganha `locacao`.

## Estratégia de teste
| Requisito / CA | Tipo de teste | Onde |
|---|---|---|
| R1 / CA1 | unitário + banco | `nfse-core` `lista_servicos`; `nfse-db` serviço 990301 salvo |
| R2 / CA2, CA3 | banco | `nfse-db` `imoveis::testes` |
| R3, R5 / CA4 | integração | `nfse-emissor/src/testes.rs` |
| R4 / CA5, CA6 | unitário | `nfse-emissor` `montagem` (CA6: 33,33% × 1.000,00 = 333,30) |
| R5, R6 / CA7–CA10 | XSD com xmllint | `nfse-xml` `valida_no_xsd_oficial`, laço só NT 009 |
| R7, R8, R9, R12, R16 / CA11–CA14, CA17, CA21, CA22 | unitário + integração | `nfse-core` `Dps::validar`; `nfse-emissor` (número não reservado) |
| R10 / CA15 | unitário | `nfse-pdf` prévia 99.03 |
| R11 / CA16 | integração | `nfse-emissor` `copia` |
| R13 / CA18 | integração | `nfse-emissor` recorrência e importação |
| R14 / CA19 | banco | `nfse-db` `imoveis::testes` |
| R15 / CA20 | banco | `nfse-db` `transferencia::testes` |
| Invariante "outros subitens iguais" | regressão | testes XSD e `leiaute_nt004_mantem_a_ordem_anterior` sem mudança |

## Riscos e mitigação
- Rodar o app aplica a migração 0011 no banco real em `%APPDATA%`. Para testar, usar uma cópia do banco.
- Regras da NT 009 não cobertas aqui (E0937/E0938, Q2, Q4, Q5) seguem a spec: unidade sempre, ajuste maior aceito e pelo menos um bem móvel. Rejeição da Sefin vira ajuste.
- Os 99.03.04 e 99.03.05 ficam sem conferência de `cClassTrib`, porque o anexo VIII não lista nenhum. A Sefin decide.

## Rollback
Reverter os commits. A tabela `imovel` fica sem uso, sem efeito nos bancos já migrados, e as DPS antigas não têm os campos novos.

## Decisões que viram ADR
- → [ADR 0019](../../decisoes/0019-cadastro-de-imoveis-e-copia-na-nota.md): o cadastro de imóveis com unidades e ajustes em JSON (`unidades_json`) e a cópia do imóvel no pedido e na DPS gravada.
