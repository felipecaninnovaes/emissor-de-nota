# 0007 — Tarefas

Cada tarefa: um commit, `just check` verde ao terminar, um teste que a prova. Tarefa com mudança visível para quem usa o app acrescenta a linha no `CHANGELOG.md` (`## Não publicado`) no mesmo commit.

- [x] **T1** — Plano, tarefas, spec (Q1, Q3, correlação) e ADR do cadastro de imóveis
  - Requisitos: —
  - Arquivos: `docs/specs/0007-*/{spec,plan,tasks}.md`, `docs/decisoes/NNNN-cadastro-de-imoveis.md` (via `/adr`)
  - Teste: —
  - Verificar: `just check`

- [x] **T2** — Lista nacional com 99.03/99.04 e tabela de correlação do anexo VIII
  - Requisitos: R1, R8 (dados)
  - Arquivos:
    - `crates/nfse-core/examples/gerar_lista_servicos.rs` (2º argumento: anexo VIII)
    - `crates/nfse-core/dados/lista-servicos-nacional.tsv`
    - `crates/nfse-core/dados/correlacao-locacao.tsv`
    - `crates/nfse-core/src/locacao.rs` (carga da tabela)
    - `docs/desenvolvimento.md` (comando do gerador)
  - Teste:
    - `lista_servicos::testes`: 990301 e 990401 com a descrição do anexo VIII
    - `locacao::testes`: combinações do 99.03 e do 99.04, incluindo 020102 só com 1.1002.20.00
    - `nfse-db` `servicos::testes`: serviço 990301 salvo (CA1)
  - Verificar: `just test -p nfse-core`, `just test -p nfse-db servico`
  - As planilhas ficam na raiz do projeto e **não entram no commit**.

- [x] **T3** — Tipos da locação e regras em `Dps::validar`; `tribISSQN` no cadastro do serviço
  - Requisitos: R7, R8, R9, R12, R16
  - Arquivos: `crates/nfse-core/src/locacao.rs`, `crates/nfse-core/src/modelo.rs`, `crates/nfse-db/src/servicos.rs`, `docs/fiscal.md`
  - Teste: `locacao::testes::*` (CA11, CA12, CA13, CA14, CA17, CA22 no nível da DPS); `servicos::testes::locacao_exige_nao_incidencia` (CA21)
  - Verificar: `just test -p nfse-core`, `just test -p nfse-db`

- [x] **T4** — `imovel` e `bensMoveis` na DPS da NT 009
  - Requisitos: R5, R6
  - Arquivos: `crates/nfse-xml/src/dps.rs`, `docs/fiscal.md`
  - Teste:
    - `dps::testes::valida_no_xsd_oficial` ganha um laço só NT 009 com estes casos:
      - CA7: CIB e ajustes 01, 03 e 04
      - CA8: endereço e tipo 99
      - CA9: 99 unidades
      - CA10: 2 bens móveis
    - `dps::testes::imovel_na_ordem_do_leiaute`
    - Os testes existentes ficam iguais (invariante).
  - Verificar: `just test -p nfse-xml`; `just test -p nfse-xml -- --ignored valida_no_xsd_oficial` (xmllint no PATH)

- [x] **T5** — Pedido com imóvel e bens móveis; copropriedade em `montar_dps`; prévia
  - Requisitos: R3, R4, R7 (imóvel de outra empresa)
  - Arquivos: `crates/nfse-emissor/src/lib.rs`, `montagem.rs`, `previa.rs`, `testes.rs`
  - Teste: `testes::locacao_copropriedade_*` (CA5, CA6 = 333,30), `testes::locacao_invalida_nao_reserva_numero` (CA11, CA17 sem reservar número), `testes::imovel_de_outra_empresa_recusado`
  - Verificar: `just test -p nfse-emissor`

- [x] **T6** — Cadastro de imóveis no banco
  - Requisitos: R2, R14
  - Arquivos: `crates/nfse-db/migrations/0011_imoveis.sql` (CRLF), `crates/nfse-db/src/imoveis.rs`, `lib.rs`, `empresas.rs` (laço de `excluir_empresa`)
  - Teste: `imoveis::testes::salva_e_le_igual` (CA2), `imoveis::testes::recusa_*` (CA3), `imoveis::testes::nao_desativa_com_nota_incerta` (CA19), `empresas::testes` (excluir empresa com imóvel)
  - Verificar: `just test -p nfse-db`

- [x] **T7** — Tela Imóveis
  - Requisitos: R2
  - Arquivos: `crates/app/src/comandos/imoveis.rs`, `comandos/mod.rs`, `main.rs` (`generate_handler!`), `crates/app/ui/index.html`, `ui/js/imoveis.js`, `ui/js/navegacao.js`, `ui/app.js`, `CHANGELOG.md`
  - Teste: comandos finos sobre `nfse-db` (já testado na T6); conferência no app com `just run` sobre uma cópia do banco
  - Verificar: `just check`; `just run`

- [x] **T8** — Tela Emitir com imóvel e bens móveis
  - Requisitos: R3, R6, R9, R10 (revisão)
  - Arquivos: `crates/app/src/comandos/emissao.rs` (`PedidoDto`, `PreviaDto`), `comandos/servicos.rs` (campo `locacao`), `ui/index.html`, `ui/js/emitir.js`, `CHANGELOG.md`
  - Teste: `nfse-emissor` `testes::ajuste_da_nota_nao_muda_o_cadastro` (CA4)
  - Verificar: `just check`; `just run` (Homologação, até a prévia em PDF)

- [x] **T9** — Copiar, refazer e substituir nota de locação
  - Requisitos: R11
  - Arquivos: `crates/nfse-emissor/src/copia.rs`, `crates/app/src/comandos/notas.rs` (`RefazerDto`), `ui/js/notas.js` (`levarParaEmissao`)
  - Teste: `testes::copiar_nota_de_locacao_traz_imovel_e_ajustes` (CA16)
  - Verificar: `just test -p nfse-emissor`

- [x] **T10** — Recorrência, planilha e lote recusam locação
  - Requisitos: R13
  - Arquivos: `crates/nfse-emissor/src/lib.rs` (`emitir_recorrencia`, `validar_importado`), `importacao.rs`, `crates/app/src/comandos/recorrencias.rs`, `CHANGELOG.md`
  - Teste: `testes::recorrencia_de_locacao_recusada`, `testes::planilha_com_locacao_recusa_so_a_linha` (CA18)
  - Verificar: `just test -p nfse-emissor`

- [x] **T11** — Prévia e DANFSe com os dados da locação
  - Requisitos: R10
  - Arquivos: `crates/nfse-pdf/src/dados.rs` (`gLocacao`, `gUnidImob`, `vCalcAjusteBCLocImoveis`; `inscImobFisc` também no caminho da NT 009), `crates/nfse-pdf/src/testes.rs`
  - Teste: `testes::previa_locacao_*` (CA15); `dados::testes::danfse_da_nfse_exemplo_nao_muda` continua verde
  - Verificar: `just test -p nfse-pdf`

- [x] **T12** — Imóveis na exportação de empresas
  - Requisitos: R15
  - Arquivos: `crates/nfse-db/src/transferencia.rs`, `CHANGELOG.md`
  - Teste: `transferencia::testes::exporta_e_importa_imoveis` (CA20); um pacote sem `imoveis` continua importando
  - Verificar: `just test -p nfse-db`

- [x] **T13** — Documentação final
  - Requisitos: —
  - Arquivos: `docs/fiscal.md`, o documento de uso das telas (lista no README), `docs/arquitetura.md` se o fluxo mudou, `CHANGELOG.md` (o que faltar)
  - Teste: —
  - Verificar: `just check`

## Notas de desvio
<!-- T#: o que mudou em relação ao plano e por quê -->
- T2: o gerador exige os dois anexos e grava a correlação com `cClassTrib` sempre presente; a leitura que indicava 99.03.04/05 sem `cClassTrib` estava errada (colunas desalinhadas), e a spec e o plano foram corrigidos.
- T3: os testes das regras ficaram em `locacao::testes` (perto dos tipos), não em `modelo::testes`; `Dps::validar` foi dividida (`validar_ibs_cbs`, `validar_locacao`) por passar de ~140 linhas. Os campos novos de `IbsCbs` entraram nos literais de teste de `nfse-xml` e `nfse-emissor`. `docs/fiscal.md` ganhou as regras já nesta tarefa.
- T4: os casos XSD da locação também cobrem copropriedade de 100% com desconto condicionado e sem ajustes; o teste de bens móveis confere o escape de `&` na descrição.
- T5: a conferência do `id_cadastro` de outra empresa e o teste `imovel_de_outra_empresa_recusado` passam para a T6, que cria a tabela `imovel`. Os outros testes são `locacao_copropriedade_divide_valor_e_descontos` (CA5, com desconto condicionado), `locacao_copropriedade_arredonda_meio_para_cima` (CA6), `locacao_com_100_por_cento_mantem_o_valor_e_vai_para_a_sefin`, `locacao_invalida_nao_reserva_numero` (CA11, CA17) e `imovel_em_servico_sem_ibs_cbs_e_recusado`. Este último cobre uma regra nova em `validar_com`: sem IBS/CBS no serviço, o imóvel sumiria da DPS sem aviso. As retenções e o líquido usam a parte do locador, e o líquido desconta os descontos. O `PreviaDto` ganhou `locacao` (copropriedade, total e descontos totais), mas o `PedidoDto` só envia o imóvel a partir da T8. O `previa.rs` não mudou, porque a prévia em PDF usa a DPS de `validar` e o desenho é da T11. Ficou um `valor_liquido` só para os testes.
- T6: a conferência das unidades saiu de `validar_imovel` para `validar_unidades` (`nfse-core`), e o cadastro a chama por `modelo::erros_das_unidades`. A NBS dos ajustes continua só na nota, que conhece o serviço. `Imovel::validar` (`nfse-db`) devolve o primeiro erro como `campo: motivo` (`copropriedade:`, `unidades[2].ajustes[1]:`), para a T7 levar a mensagem para junto do campo. O inquilino tem de estar vinculado à empresa. Os testes ficaram assim:
  - `imoveis::testes::salva_e_le_igual` (CA2);
  - `imoveis::testes::recusa_unidades_e_copropriedade_fora_do_limite` (CA3, que confere também 99 unidades, CIB, tipo 99 sem descrição e município);
  - `imoveis::testes::recusa_inquilino_e_imovel_de_outra_empresa`;
  - `imoveis::testes::nao_desativa_com_nota_incerta` (CA19, que confere também que a DPS gravada não muda);
  - a exclusão de empresa com imóvel, que ficou em `dps::testes::exclusao_de_empresa_depende_do_historico`, onde já estava o teste de exclusão;
  - `nfse-emissor` `testes::imovel_de_outra_empresa_recusado`, que veio da T5: `validar_com` recusa `id_cadastro` de outra empresa ou inexistente.
- T7: o teste ficou em `comandos::imoveis::testes` (`emissor-nfse`): a empresa vem do argumento do comando, não do corpo, e o nome do inquilino é só de leitura. `desativar_imovel` confere no comando que o imóvel é da empresa, porque `Banco::desativar_imovel` recebe só o id. O inquilino cujo vínculo com a empresa foi desfeito aparece vazio no diálogo. As unidades e os ajustes são montados de `<template>` do `index.html`, com nomes por posição (`u2_a1_valor`), para o erro `campo: motivo` achar o campo. O CSS ganhou três regras para os blocos das unidades. A conferência no app (`just run`) fica com o usuário.
- T8: o `testes::ajuste_da_nota_nao_muda_o_cadastro` (CA4) passou de primeira, porque o backend da T5 e da T6 já usa a cópia do imóvel; ele fica como guarda. O teste que falhou antes foi o novo `comandos::emissao::testes::pedido_leva_imovel_e_bens_moveis` (`emissor-nfse`): o `PedidoDto` descartava o imóvel e os bens. O `PreviaDto` não mudou: o `locacao` da T5 basta para a revisão, que monta as unidades e os bens a partir do pedido. O JS dos blocos ficou num módulo próprio, `ui/js/locacao.js`, porque o `emitir.js` já passava de 700 linhas. Ele reaproveita de `imoveis.js` os ajustes (`novoAjuste`, `exigirDescricao`, `lerAjustes`) e o seletor de tipo do `<template>`, sem repetir a lista. Também mudaram o `formularios.js` (formatos `ncm` e `quantidade`) e o `estilo.css`. Sem tomador escolhido, o inquilino padrão vira o tomador, por `buscar_tomadores` com o nome dele, pois não há comando que leia um tomador pelo id. A conferência no app (`just run`, em Homologação, até a prévia em PDF) fica com o usuário.
- T9: o `Refazer` ganhou `imovel` e `bens_moveis`, lidos da DPS gravada. Na nota 99.03, o `valor` passa a ser o `vTotOper`, e não o `vServ`; sem isso, a cópia de uma nota a 50% sairia com metade do valor. O `testes::copiar_nota_de_locacao_traz_imovel_e_ajustes` (CA16) confere copiar e substituir; refazer usa a mesma leitura (`ler_dados_da_dps`). Na tela, `preencherLocacao` (`locacao.js`) põe a cópia da nota no lugar do imóvel de origem na lista, com "(como na nota de origem)", ou no topo, se ele saiu do cadastro. A carga da lista ganhou um contador para a resposta mais antiga não apagar a escolha. Com o serviço não encontrado, o bloco não aparece e os dados da locação não são trazidos. O CHANGELOG ganhou uma linha, que o plano não previa. A conferência no app fica com o usuário.
- T10: a regra ficou só em `Emissor::validar_com`, pela `Origem` do pedido (tudo que não é `Manual`), e não em `emitir_recorrencia`, `importacao.rs` nem `recorrencias.rs`: o lote do mês (`listar_recorrencias`), a prévia da planilha e do e-mail (`validar_importado`) e a emissão já passam por ela. A recusa entra em `regras`, que vêm antes da DPS inválida, então a mensagem da R13 é a que aparece na emissão. Os pedidos por e-mail também são recusados, pois usam a origem `Planilha`. O `docs/fiscal.md` ganhou a regra.
- T11: o leiaute do DANFSe não tem quadro para a locação, então o imóvel e os bens móveis entram nas Informações Complementares (`locacao` e `unidade` em `dados.rs`), como a obra; com muitas unidades, o texto é cortado com reticências antes dos totais aproximados. O `vCalcAjusteBCLocImoveis` ocupa o campo "Exclusões" do IBS/CBS, que antes ficava sempre em traço. A inscrição da NT 009 sai em cada unidade; o caminho `imovel/inscImobFisc` do leiaute antigo continua no "Insc. Imob.:". Os testes são `previa_locacao_mostra_imovel_unidades_e_ajustes` (CA15), `previa_locacao_mostra_os_bens_moveis` e `danfse_locacao_le_o_ajuste_calculado_pela_sefin`. O CHANGELOG e o `docs/fiscal.md` ganharam a regra.
- T12: `EmpresaExportada.imoveis` tem `#[serde(default)]`, como a `chave_pix`, e a versão do pacote continua 1. O inquilino vai pelo documento e só quando ainda é tomador da empresa, para estar entre os `tomadores` do pacote. Na importação, o imóvel de mesma descrição (pela `chave_nome`) é atualizado. Os imóveis são conferidos por `Imovel::validar` antes da transação, e o inquilino ausente do pacote derruba tudo, como na recorrência. Os testes são `exporta_e_importa_imoveis` (CA20, com reimportação e pacote antigo sem `imoveis`) e `importacao_de_imovel_invalido_nao_grava_nada`. Fora do plano, mudaram também a prévia da importação (`empresas.js`, contagem de imóveis), o `docs/arquitetura.md` e o `docs/usuario.md`. A ADR 0015, já aceita, não foi alterada.
- T1: feita nos commits do plano e da ADR 0019 (`6666856`, `8e0e1be`); só a marcação ficou para a T13.
- T13: o `docs/fiscal.md` já tinha ganhado as regras em cada tarefa. O `docs/usuario.md` ganhou a tela Imóveis (item 6 de Cadastros), a seção "Nota de locação" em Emitir e a recusa no lote e na planilha. O `docs/arquitetura.md` ganhou o `locacao` no `nfse-core`, os imóveis no `nfse-db` e o fluxo da nota de locação. O `docs/escopo.md` ganhou a locação como feita e a locação por recorrência e planilha como pendente. No CHANGELOG, saíram as frases "vem nas próximas etapas". O status da spec passa a "implementada" depois do `/review`.
