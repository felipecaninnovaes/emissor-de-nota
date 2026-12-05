# 0007 — Locação de bens imóveis e móveis (subitens 99.03 e 99.04)

- **Status:** implementada <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe CN
- **Data:** 2026-12-03
- **ADRs relacionados:** [0005](../../decisoes/0005-xsd-de-producao-restrita.md) (XSD de Produção Restrita); [0012](../../decisoes/0012-retencoes-em-percentual.md) (retenções); [0019](../../decisoes/0019-cadastro-de-imoveis-e-copia-na-nota.md) (cadastro de imóveis e cópia do imóvel na nota)
- **Issue:** #11

## Contexto e problema
A NT 009 (SE/CGNFS-e, v1.01) criou o tratamento da locação, cessão onerosa e arrendamento de bens imóveis (subitem 99.03 do código de tributação nacional) e da locação de bens móveis (99.04). Com a Reforma Tributária (LC 214/2025), a partir de 01/01/2027 o locador pessoa física acima dos limites legais (mais de 3 imóveis locados e receita de aluguel acima de R$ 240 mil/ano) emite NFS-e Nacional com o CNPJ técnico, e o escritório passa a emitir notas de aluguel para esses clientes.

Hoje o emissor não gera nada de imóvel na DPS (`crates/nfse-xml/src/dps.rs`; só o PDF lê `imovel/inscImobFisc`), e a lista nacional embutida (`crates/nfse-core/dados/lista-servicos-nacional.tsv`, anexo B de 22/01/2026) não tem os subitens 99.03 e 99.04. Não dá para cadastrar o serviço nem emitir a nota.

Fontes: XSD `xsd/v1.01-prodrest-20261124` (NT 009, `TCRTCInfoImovel`, `TCRTCLocacaoImovel`, `TCRTCUnidadesImobiliarias`, `TCRTCValoresBCImoveis`, `TCRTCInfoBensMoveis`) e anexo VIII, tabela de correlação v01.02.00 de 26/10/2026. Pelo anexo VIII:

| cTribNac | NBS | cIndOp | cClassTrib |
|---|---|---|---|
| 99.03.01 a 99.03.05 | 1.1002.10.00 (residencial) e 1.1002.20.00 (não residencial) | 020101 ou 020102 | 200027 (redução de 70%), 200026 (80%, zonas reabilitadas, só em alguns subitens), 221001; 200048 com cIndOp 030101 no 99.03.01 |
| 99.04.01 | 1.1101.xx.00 e 1.1102.xx.00 | 010101, 010102, 010103 ou 010106 | 000001 |

A tabela acima é um resumo. A planilha do anexo VIII é mais restrita:
- 020102 só aparece com a NBS 1.1002.20.00.
- 200026 só aparece no 99.03.01.
- 030101/200048 só aparecem no 99.03.01 com a NBS 1.1002.10.00.
- 99.03.02 a 99.03.05 aceitam só 200027 e 221001 (99.03.04 e 99.03.05, só 200027).

Por isso, a conferência de R8 usa a tabela gerada da planilha (`dados/correlacao-locacao.tsv`), não este resumo.

O CNPJ técnico em si não exige mudança: no leiaute é um CNPJ comum em `prest/CNPJ`, com `opSimpNac` 1.

## Objetivos
- Emitir pela tela Emitir uma NFS-e de locação de imóvel (99.03) com o grupo `IBSCBS/imovel` completo e aceita pela Sefin.
- Emitir pela tela Emitir uma NFS-e de locação de bens móveis (99.04) com o grupo `IBSCBS/bensMoveis`.
- Cadastrar cada imóvel uma vez e reaproveitá-lo todo mês, ajustando só o que mudou.
- Barrar antes de reservar número as combinações que a Sefin rejeita.

## Fora de escopo
- Intermediário (`<interm>`, a imobiliária na nota do aluguel): spec própria, porque vale para qualquer serviço.
- Recorrência mensal, planilha e lote para notas de locação. Esses caminhos recusam serviço de locação com mensagem clara (R13).
- Condomínio (`gCondominio`, subitem 99.05) e demais operações com bens imóveis da seção 2.6 da NT 009.
- Calcular IBS/CBS, a redução de 70% ou `vCalcAjusteBCLocImoveis`: é a Sefin quem calcula (como já acontece com o IBS/CBS).
- Conferir se o locador está obrigado a emitir (limites de 3 imóveis e R$ 240 mil).
- Procuração eletrônica da imobiliária (spec 0005).
- Leiaute NT 004: a locação só existe na NT 009 (R12).

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | A lista nacional embutida passa a ter os subitens 99.03.01 a 99.03.05 e 99.04.01, com as descrições do anexo VIII v01.02.00, e o cadastro de serviço os aceita como `cTribNac`. O anexo B mais recente (v1.01 de 22/01/2026, o mesmo que gerou a lista atual) só tem o 99.01.01 no item 99, então esses códigos vêm do anexo VIII; o resto da lista continua vindo do anexo B, e a primeira linha do TSV registra as duas origens. As NBS de locação (1.1002.xx.00, 1.1101.xx.00, 1.1102.xx.00) já estão em `nbs.tsv`. | obrigatório |
| R2 | Há um cadastro de **imóveis** por empresa (locador): descrição, município do imóvel (IBGE), percentual de copropriedade do locador (padrão 100,00%), inquilino padrão (opcional) e de 1 a 99 **unidades imobiliárias**. Cada unidade tem inscrição imobiliária fiscal (opcional), identificação por CIB **ou** endereço (CEP, logradouro, número, complemento, bairro) e uma lista de **ajustes padrão** da base (tipo 01, 02, 03, 04 ou 99; descrição obrigatória no tipo 99; valor). | obrigatório |
| R3 | Na tela Emitir, com um serviço de subitem 99.03, escolher o imóvel é obrigatório. Os ajustes de cada unidade vêm do cadastro e podem ser alterados só naquela nota, sem mudar o cadastro. A data de vencimento original (`dVencOrig`) e os descontos totais (incondicionado e condicionado) da operação são informados na nota (opcionais). | obrigatório |
| R4 | Em nota 99.03, o valor digitado é o **valor total da operação** (`vTotOper`). O sistema calcula `vServ` = copropriedade × `vTotOper`, `vDescIncond` = copropriedade × `vDescIncondTot` e `vDescCond` = copropriedade × `vDescCondTot`, arredondados no centavo, meio para cima (Q1), e a revisão mostra o total e a parte do locador. Com 100% os valores são iguais. | obrigatório |
| R5 | A DPS de nota 99.03 leva `IBSCBS/imovel` na ordem do XSD da NT 009: `cMun`, `gLocacao` (`pCopropriedade`, `vTotOper`, `vDescIncondTot` e `vDescCondTot` quando houver, `dVencOrig` quando houver) e um `gUnidImob` por unidade (`inscImobFisc` se houver, `cCIB` ou `end`, um `gAjusteBCLocImoveis` por ajuste com `tpAjusteBCLocImoveis`, `xTpAjusteBCLocImoveis` só no tipo 99, e o valor). | obrigatório |
| R6 | Na tela Emitir, com um serviço de subitem 99.04, a nota leva de 1 a 1.000 bens móveis (NCM com 8 dígitos, descrição de até 150 caracteres e quantidade de 1 a 999), gerados em `IBSCBS/bensMoveis` na ordem do XSD. | obrigatório |
| R7 | `Emissor::validar` recusa, antes de reservar número, junto dos outros problemas: nota 99.03 sem imóvel ou sem unidade; unidade sem CIB nem endereço; CIB fora do formato `TSCodCIB`; copropriedade fora de (0; 100]; ajuste de tipo 01 a 04 com NBS diferente de 1.1002.10.00 e 1.1002.20.00; ajuste tipo 04 com NBS diferente de 1.1002.10.00; tipo 99 sem descrição; nota 99.04 sem bem móvel ou com NCM inválido. | obrigatório |
| R8 | `Emissor::validar` recusa nota 99.03 ou 99.04 cujo serviço tenha NBS, cIndOp ou cClassTrib fora das combinações do anexo VIII, indicando a combinação aceita. A tabela de correlação é gerada da planilha do anexo VIII e fica no backend (`nfse-core`), não no JS. | obrigatório |
| R16 | O serviço de subitem 99.03 ou 99.04 usa `tribISSQN` 4 (não incidência): o cadastro do serviço e `Emissor::validar` recusam outro valor (Q3). | obrigatório |
| R9 | Imóvel ou bens móveis em serviço que não seja 99.03 ou 99.04 não vão para a DPS: a tela Emitir só mostra esses campos para os subitens correspondentes, e `Emissor::validar` recusa o pedido que os traga para outro subitem. | obrigatório |
| R10 | A revisão e a prévia em PDF (spec 0006) mostram o imóvel (município, copropriedade, unidades e ajustes) ou os bens móveis, e o DANFSe lê `gLocacao`, `gUnidImob` e `vCalcAjusteBCLocImoveis` da NFS-e autorizada. | desejável |
| R11 | Copiar, refazer e substituir uma nota de locação trazem o imóvel, os ajustes da nota e os bens móveis da nota original. | obrigatório |
| R12 | Com o ambiente configurado no leiaute NT 004, `Emissor::validar` recusa nota 99.03 ou 99.04 dizendo que a locação exige o leiaute NT 009 (Configurações → Leiaute da DPS). | obrigatório |
| R13 | Recorrência, planilha e lote recusam serviço de subitem 99.03 ou 99.04, com a mensagem de que a nota de locação, por enquanto, só sai pela tela Emitir. | obrigatório |
| R14 | O imóvel não pode ser excluído enquanto houver nota em `enviando` ou `incerta` que o use; as notas autorizadas guardam a própria cópia dos dados do imóvel na DPS e não mudam se o cadastro mudar. | obrigatório |
| R15 | A exportação de empresas (`.nfemp`, ADR 0015) leva os imóveis da empresa, e a importação os recria. | desejável |

## Critérios de aceite
Cada critério vira pelo menos um teste.

- **CA1 (R1)** — Dado a lista embutida, quando se procura `990301` e `990401`, então os dois existem com a descrição do anexo VIII, e um serviço com esses códigos é salvo.
- **CA2 (R2)** — Dado um imóvel com 2 unidades (uma por CIB, outra por endereço) e ajustes 01 e 03, quando é salvo e lido de novo, então os dados voltam iguais.
- **CA3 (R2)** — Dado um imóvel com 0 ou com 100 unidades, ou com copropriedade 0 ou 100,01, quando é salvo, então é recusado com o erro junto do campo.
- **CA4 (R3, R5)** — Dado um imóvel com ajuste padrão de condomínio de R$ 500,00, quando a nota é emitida com o condomínio alterado para R$ 520,00, então a DPS leva 520,00 e o cadastro continua com 500,00.
- **CA5 (R4)** — Dado copropriedade 50,00% e `vTotOper` R$ 3.000,00 com desconto incondicionado total de R$ 100,00, quando a DPS é montada, então `vServ` = 1.500,00, `vDescIncond` = 50,00, `vTotOper` = 3.000,00 e `vDescIncondTot` = 100,00.
- **CA6 (R4)** — Dado copropriedade 33,33% e `vTotOper` R$ 1.000,00, quando a DPS é montada, então `vServ` = 333,30 (arredondamento meio para cima, Q1).
- **CA21 (R16)** — Dado um serviço 99.03.01 com `tribISSQN` 1 (tributável), quando é salvo ou a nota é validada, então é recusado indicando a não incidência.
- **CA22 (R8)** — Dado um serviço 99.03.01 com NBS 1.1002.10.00 e cIndOp 020102, quando a nota é validada, então é recusada (no anexo VIII, 020102 só vale com 1.1002.20.00).
- **CA7 (R5)** — Dado uma nota 99.03.01 com 1 unidade, CIB e ajustes 01, 03 e 04, quando a DPS é gerada, então ela valida com `xmllint` no XSD da NT 009 (`v1.01-prodrest-20261124`) e os elementos de `imovel` estão na ordem do XSD.
- **CA8 (R5)** — Dado uma unidade com endereço em vez de CIB e um ajuste tipo 99 com descrição, quando a DPS é gerada, então valida no XSD e leva `end` e `xTpAjusteBCLocImoveis`.
- **CA9 (R5)** — Dado um imóvel com 99 unidades, quando a DPS é gerada, então valida no XSD com 99 `gUnidImob`.
- **CA10 (R6)** — Dado uma nota 99.04.01 com 2 bens móveis, quando a DPS é gerada, então valida no XSD com 2 `bensMoveis`.
- **CA11 (R7)** — Dado uma nota 99.03 sem imóvel, ou com ajuste tipo 04 e NBS 1.1002.20.00, ou com tipo 99 sem descrição, quando é validada, então cada problema é acusado e nenhum número é reservado.
- **CA12 (R7)** — Dado uma nota 99.04 sem bens móveis ou com NCM de 7 dígitos, quando é validada, então é recusada sem reservar número.
- **CA13 (R8)** — Dado um serviço 99.03.01 com cIndOp 020201 ou com cClassTrib 000001, quando a nota é validada, então é recusada indicando as combinações aceitas; com cIndOp 020101 e cClassTrib 200027, é aceita.
- **CA14 (R9)** — Dado um pedido com imóvel para um serviço 01.01.01, quando é validado, então é recusado.
- **CA15 (R10)** — Dado uma nota 99.03 na revisão, quando se gera a prévia em PDF, então ela mostra o município do imóvel, a copropriedade, as unidades e os ajustes.
- **CA16 (R11)** — Dado uma nota 99.03 autorizada com ajustes alterados na nota, quando é copiada para nova emissão, então o imóvel e os ajustes da nota original vêm preenchidos.
- **CA17 (R12)** — Dado o ambiente em NT 004, quando uma nota 99.03 é validada, então é recusada com a orientação de trocar o leiaute, sem reservar número.
- **CA18 (R13)** — Dado uma recorrência, uma linha de planilha ou um lote com serviço 99.03, quando é processado, então a nota é recusada com a mensagem de R13 e as demais seguem normalmente.
- **CA19 (R14)** — Dado uma nota autorizada de um imóvel, quando o cadastro do imóvel muda, então a DPS gravada não muda; dado uma nota `incerta` do imóvel, quando se tenta excluí-lo, então a exclusão é recusada.
- **CA20 (R15)** — Dado uma empresa com 2 imóveis, quando é exportada e importada em outro banco, então os 2 imóveis são recriados com unidades e ajustes.

## Casos de borda e erros
- Copropriedade com mais de 2 casas decimais: recusada (`TSDec3V2`).
- Ajuste com valor maior que a parte do locador: aceito pelo emissor (a Sefin decide); confirmar em Q4.
- Mesmo tipo de ajuste repetido na mesma unidade: permitido pelo XSD (até 1.000); o emissor aceita.
- Imóvel de outro município que não o da empresa: permitido; `cMun` é o do imóvel.
- Serviço 99.03 com ISSQN marcado como tributável: recusado (R16).
- Rejeição da Sefin por regra da NT 009 não prevista aqui (por exemplo E0937/E0938): a nota fica rejeitada como qualquer rejeição, com a mensagem da Sefin.
- Inquilino padrão do imóvel desvinculado da empresa: o imóvel continua; a tela Emitir pede outro tomador.

## Invariantes (o que não pode mudar)
- As garantias da emissão de [fiscal.md](../../fiscal.md): validar antes de reservar número, `enviando` antes do envio e, em resposta incerta, consultar antes de reenviar.
- DPS de qualquer outro subitem sai byte a byte igual à de hoje, nos dois leiautes.
- O leiaute NT 004 continua sem os grupos de locação.
- Regras fiscais e tabelas só no backend; a interface só exibe (AGENTS.md, Convenções).
- XML só pelo gerador de `nfse-xml`.

## Restrições
- O cadastro de imóveis é tabela nova: migração de banco (versão no mínimo minor). Os dados do imóvel usados na nota ficam no pedido/DPS gravada, sem coluna nova na tabela `dps`; se for preciso, vai em `ajustes.rs`.
- Mudança fiscal: testes com `xmllint` no XSD da NT 009 e `docs/fiscal.md` atualizado.
- Testes reais na Produção Restrita só com pedido explícito; em Produção, executados pelo usuário.
- Dados de imóveis e inquilinos são dados de clientes: nada disso em log, testes ou documentação (testes com dados fictícios).

## Questões em aberto
- [x] **Q1** — Arredondamento de `vServ` = copropriedade × `vTotOper`: arredondar ou truncar no centavo? Resolvida em 03/12/2026: arredondar meio para cima (`Valor::aplicar`), também nos descontos.
- [ ] **Q2** — O grupo `gUnidImob` é obrigatório para cIndOp 020101/020102 (comentário da issue cita a E0938)? O XSD o tem como opcional; esta spec o exige sempre no 99.03 (R2, de 1 a 99 unidades). Confirmar a regra no Anexo I.
- [x] **Q3** — Qual `tribISSQN` o serviço 99.03/99.04 deve usar (o anexo VIII os classifica como sem incidência de ISS)? Resolvida em 03/12/2026: exigir 4 (não incidência) no cadastro do serviço e em `Emissor::validar` (R16).
- [ ] **Q4** — A Sefin aceita ajustes cuja soma passe da parte do locador?
- [ ] **Q5** — `bensMoveis` é obrigatório no 99.04 ou só quando o bem tem NCM?
- [x] **Q6** — De onde vêm os códigos 99.03 e 99.04? Resolvida em 03/12/2026: o anexo B v1.01 de 22/01/2026 é o mais recente e não os tem; vêm do anexo VIII v01.02.00 (R1).
- [ ] **Q7** — Bens móveis da 99.04 devem ter cadastro (como os imóveis) em vez de serem digitados na nota? Esta spec os digita na nota (R6).

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-03 | Rascunho | Issue #11 e entrevista |
| 2026-12-03 | R1 com a origem dos códigos 99.03/99.04 (anexo VIII); Q6 resolvida | O anexo B v1.01 de 22/01/2026 só tem o 99.01.01 no item 99 |
| 2026-12-03 | Aprovada | Revisão do usuário |
| 2026-12-03 | Q1 e Q3 resolvidas (CA6 = 333,30; R16 e CA21 novos); R8 passa a usar a tabela gerada da planilha do anexo VIII (CA22 novo) | Decisões do usuário no `/plan`; a planilha tem restrições que o resumo de Contexto não mostra |
| 2026-12-03 | Corrigida a nota sobre o anexo VIII: 99.03.04 e 99.03.05 listam `cClassTrib` (200027); R8 confere sempre os quatro códigos | Leitura da planilha na T2 (a anterior desalinhava colunas vazias) |
| 2026-12-05 | Implementada | Tarefas T1 a T13 concluídas; conferência no app e CI do PR validados pelo usuário. Desvios em [tasks.md](tasks.md): a recusa de R13 fica só em `Emissor::validar`, pela origem do pedido, e vale também para os pedidos por e-mail; a locação vai nas Informações Complementares do PDF, porque o DANFSe não tem quadro para ela, e o `vCalcAjusteBCLocImoveis` em "Exclusões" do IBS/CBS. Na revisão final, as descrições do bem móvel e do ajuste 99 passaram a ser conferidas como `TSString` |
