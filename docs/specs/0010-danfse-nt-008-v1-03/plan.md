# 0010 — Plano técnico

- **Spec:** [spec.md](spec.md)
- **Status:** aprovado

## Abordagem
Tudo fica no `nfse-pdf`: `dados.rs` extrai e formata, `lib.rs` desenha. A API pública (`gerar_danfse`, `gerar_previa`) não muda; muda a struct `dados::Danfse`, que só o crate e os testes usam. Leiaute conferido no Anexo I e nas notas 5, 6, 9, 10 e 12 do item 2.4.5 da NT 008 v1.03, e caminhos das tags no XSD `v1.02-prodrest-20261208`.

**Questões resolvidas aqui.**
- **Ajustes da base na prévia:** ficam "-". A spec 0006 (R10) deixa em traço os valores de IBS/CBS da prévia, e o `vISSQN` dela é estimado. Só o DANFSe da nota autorizada faz a soma do R3.
- **`IBSCBS/imovel` sem `gLocacao` (R8):** a nota 10 cita `cCIB`, `CEP` e `inscImobFisc` direto no `imovel`, mas no XSD v1.02 eles estão em cada `gUnidImob`. As duas formas são lidas.

**dados.rs**
- `totais_aproximados` (`dados.rs:715`): "Simples Nacional:" vira "Alíquota no Simples Nacional:" (R5).
- **Soma em centavos.** `fn centavos(&str) -> Option<i64>` (sinal, parte inteira, até duas casas; `None` fora do formato) e `fn de_centavos(i64) -> String` saem do closure de `totais()` (`dados.rs:1012`), que hoje erra negativo com fração (`-1.50` vira `-0,50`). `totais()` passa a usá-los.
- **Ajustes da base (R3).** `IbsCbs.exclusoes` vira `ajustes_base`, o valor absoluto da soma de:
  - `vDescIncond` (DPS, `valores/vDescCondIncond`);
  - `vCalcAjusteBCIBSCBS` ou, na falta, `vCalcAjusteBCLocImoveis` (`infNFSe/IBSCBS/valores`);
  - `vISSQN` (`Sefin::v_issqn`);
  - `vPis` e `vCofins` (DPS, `valores/trib/tribFed/piscofins`);
  - `vAjusteBCIBSCBSComExt` (DPS, `valores/vAjusteBC`).

  Traço se nenhum vier; campo fora do formato é ignorado. Na prévia, traço, sinalizado por um campo novo `Sefin::previa` (`true` em `sefin_da_previa`).
- **Informações Complementares (R7, R8)**, na ordem da NT: Inf. Cont.; NFS-e Subst.; Doc. Ref.; Inf. Obra; Inf. Imóvel; Insc. Imob.; texto da locação (inalterado); Cod. Evt.; Doc. Tec.; Núm. Ped.; Item Ped.; Inf. A. T. Mun.
  - Obra: `obra/cObra` → "Inf. Obra - Cód. Obra:"; `obra/cCIB` → "Inf. Obra - CIB:"; `obra/end/CEP` → "Inf. Obra - CEP:" (com `cep()`); `obra/end/endExt/cEndPost` → "Inf. Obra - CEP Ext.:".
  - Imóvel, só com `IBSCBS/imovel` sem `gLocacao`: "Inf. Imóvel - CIB:" e "Inf. Imóvel - CEP:", do `imovel` direto e de cada `gUnidImob`.
  - "Insc. Imob.:" da obra, do `imovel` direto e dos `gUnidImob` sem locação. Na locação, a inscrição continua dentro do texto de cada unidade.
- **Abreviação do `xInfComp` (R6).** `pub(crate) fn abreviar_inf_cont(texto: &str, inf_cont: &str, cabe: impl Fn(&str) -> bool) -> Option<String>`: o texto começa com "Inf. Cont.: {inf_cont}"; busca binária pelo maior prefixo (por `char`) de `inf_cont` com "..." que satisfaz `cabe`; `None` se nem "Inf. Cont.: ..." couber.
  - Nos dados, `cabe` é "até 2.000 caracteres" (com " | " e os totais). Com `None`, vale o `limitar` pelo fim de hoje.
  - `Danfse` ganha `inf_cont: Option<String>`, o `xInfComp` como ficou no texto, para o desenho reaplicar a regra.
- **Simples Nacional (R9 a R12).**
  - `Danfse::regime_apuracao_ibscbs_sn: String` ← `prest/regTrib/regApIBSCBSSN`. Mostra o código (a tabela ainda não saiu), `limitar(40)`, traço se ausente.
  - `Danfse::atividade_sn: Option<String>` ← `serv/cServ/cAtvSN`, `limitar(170)`. `None` suprime a linha.
  - `Danfse::simples: Option<SimplesNacional>`, `None` só com `opSimpNac` = 1. A struct tem `receita_bruta` (`infNFSe/IBSCBS/valores/vReceitaBrutaSN`), `aliquota_ibs`, `valor_ibs`, `aliquota_cbs` e `valor_cbs` (`infNFSe/IBSCBS/totCIBS/gTribSN/{pIBSSN, vIBSSN, pCBSSN, vCBSSN}`, por `valor`/`perc`) e `mostrar_tributos` (algum dos quatro presente). Na prévia (`ibscbs` = `None`), tudo em traço e sem a segunda linha.

**lib.rs**
- `cabecalho` (`lib.rs:395`): "DANFSe v2.1" (R1).
- Rótulos: "Ajustes da Base de Cálculo" e "Base de Cálculo Após Ajustes" (R2, `lib.rs:686`); "Total de Ajustes (Deduções/Reduções)" (R4, `lib.rs:617`).
- Linha do Simples do prestador (`lib.rs:525`), como no Anexo I: `c(0,1)` Simples Nacional na Data de Competência, `c(1,3)` Regime de Apuração Tributária pelo SN, `c(3,4)` Reg. Apur. Tributária pelo SN para IBS/CBS (R9).
- Depois da descrição do código de tributação, se houver `atividade_sn`: linha de largura total "Código da Atividade do Simples Nacional" (R10).
- Entre IBS/CBS e Valor Total, se houver `simples`: linha com o título "SIMPLES NACIONAL", `c(1,2)` Receita Bruta no Simples Nacional e `c(2,4)` vazia (fecha a grade, como as outras linhas) e, se `mostrar_tributos`, a linha das quatro células (R11, R12).
- `renderizar`: o `fixo` soma `LINHA` da linha do `cAtvSN` e `LINHA × (1 + mostrar_tributos)` do bloco do Simples (R13).
- Informações Complementares no desenho (R6): se o texto não couber nas linhas da caixa e houver `d.inf_cont`, aplica `abreviar_inf_cont` com `cabe` = "as linhas de `quebrar` cabem". Sem `inf_cont`, ou se nem assim couber, `linhas_que_cabem` como hoje (corte pelo fim, totais inteiros).
- `Registro` ganha `fundo: f32`, o maior y desenhado (cm), atualizado em `texto` e `retangulo`, para o CA17.
- Comentário do crate: "DANFSe v2.1 (NT 008 v1.03)" (R15).

## Alternativas descartadas
| Alternativa | Por que não |
|---|---|
| Soma dos ajustes também na prévia | Mistura o ISS estimado com valores de IBS/CBS que a prévia deixa em traço (spec 0006, R10). |
| `InfoComplementares` como struct com as partes separadas | Muda todos os testes que leem `informacoes_complementares` como texto; o "Inf. Cont." é sempre a primeira parte, então basta guardar o `xInfComp` à parte. |
| Abreviar o `xInfComp` só pelo limite de 2.000 caracteres | Na página o corte continuaria pelo fim e poderia cortar "Núm. Ped." ou "NFS-e Subst." antes do `xInfComp`, o que a NT não permite. |
| Ler CIB/CEP do imóvel só em `gUnidImob` | A nota 10 descreve o grupo pelo leiaute antigo; ler as duas formas cobre a nota e o XSD. |

## Mudanças
| Módulo / arquivo | Mudança | Requisitos |
|---|---|---|
| `crates/nfse-pdf/src/dados.rs` | totais do Simples, `centavos`, `ajustes_base`, obra e imóvel, `abreviar_inf_cont`, campos do Simples | R3, R5–R12, R14 |
| `crates/nfse-pdf/src/lib.rs` | título, rótulos, linha do prestador, linha do `cAtvSN`, bloco do Simples, alturas, abreviação no desenho, `Registro::fundo`, comentário do crate | R1, R2, R4, R6, R9–R13, R15 |
| `crates/nfse-pdf/src/testes.rs` | testes dos CA | todos |
| `crates/nfse-pdf/tests/fixtures/nfse-exemplo.danfse.txt` | fixação regravada | CA19 |
| `docs/fiscal.md`, `docs/arquitetura.md` | DANFSe v2.1 (NT 008 v1.03) | R15 |
| `CHANGELOG.md` | linha em `## Não publicado` | — |

## Contratos alterados
- `nfse_pdf::dados::Danfse`: `IbsCbs::exclusoes` vira `ajustes_base`; entram `regime_apuracao_ibscbs_sn`, `atividade_sn`, `simples` e `inf_cont`. Só o crate e os testes usam a struct.
- API pública (`gerar_danfse`, `gerar_previa`), DPS, XML e banco: sem mudança.

## Estratégia de teste
| Requisito / CA | Tipo de teste | Onde |
|---|---|---|
| R1 / CA1 | unitário (textos desenhados) | `testes::danfse_continua_com_qr_e_titulo` |
| R2, R3 / CA2 a CA5 | unitário (`dados::ler`) + desenho dos rótulos | `testes` |
| R4 / CA6 | unitário (textos desenhados) | `testes` |
| R5 / CA7 | unitário (`dados::ler`) | `testes` |
| R6 / CA8, CA9 | unitário (dados) e `linhas_que_cabem`/abreviação no desenho | `testes` |
| R7, R8 / CA10, CA11 | unitário (`dados::ler`, `ler_previa`) | `testes` |
| R9 a R12 / CA12 a CA16 | unitário (textos desenhados) | `testes` |
| R13 / CA17 | PDF de uma página e `Registro::fundo` ≤ `RODAPE` | `testes` |
| R14 / CA18 | prévia de ME/EPP | `testes` |
| CA19 | fixação | `dados::testes::danfse_da_nfse_exemplo_nao_muda` |

Os XMLs de teste montam os grupos novos com `replacen` sobre o fixture, como os testes de locação (`com_no_ibscbs`). Sem mudança na DPS, não há teste com `xmllint` (restrição da spec).

## Riscos e mitigação
- Tags do Simples com outro nome quando o XSD sair: os campos ficam em traço e a leitura é ajustada em outra mudança (questão em aberto da spec).
- Espaço: no pior caso (tomador, destinatário e intermediário completos, ISSQN com as quatro linhas, PIS/COFINS, Simples com duas linhas, `cAtvSN` e rodapé da prévia) sobram cerca de 5,3 cm para Descrição do Serviço e Informações Complementares; `altura_desc` já tem mínimo de `LINHA`. O CA17 cobre o caso.
- Busca binária na abreviação: o predicado é monotônico (prefixo maior nunca ocupa menos linhas), então o resultado é o maior prefixo que cabe.

## Rollback
Reverter os commits da branch; nada no banco, na DPS ou na API muda. Os PDFs já gerados não são afetados.

## Decisões que viram ADR
- Nenhuma: as decisões estão na spec e não são difíceis de reverter.
