# 0009 — Tarefas

Cada tarefa: um commit, `just check` verde ao terminar, um teste que a prova.

- [x] **T1** — ADR 0021: destinatário na DPS e dados do Receita Saúde fora do XML
  - Requisitos: R4, R7, R12
  - Arquivos: `docs/decisoes/0021-destinatario-e-receita-saude.md` (via `/adr`)
  - Teste: — (documento)
  - Verificar: `just check`

- [x] **T2** — `Destinatario` no `Dps`, grupo `dest` nos dois leiautes e DANFSe
  - Requisitos: R4, R5 (regras estruturais)
  - Arquivos:
    - `crates/nfse-core/src/modelo.rs` (`Destinatario`, `Dps::destinatario`, fim de `IbsCbs::destinatario_diferente_do_tomador`, regras em `Dps::validar`);
    - `crates/nfse-xml/src/dps.rs` (`indicador_destinatario`, `dest`);
    - `crates/nfse-pdf/src/dados.rs`;
    - fixtures e testes que usam o bool removido;
    - `docs/fiscal.md`.
  - Teste:
    - `nfse-xml::dps::testes`: CA9 (`indDest` 1 e `dest` válidos no XSD `20261124` e `20260727`, com `xmllint`) e CA10 (XML sem beneficiário igual ao de hoje). Reescrever `ind_dest_fica_em_inf_dps_na_nt009_e_em_ibscbs_na_nt004`.
    - `nfse-core::modelo`: nome vazio ou com mais de 150 caracteres, CPF igual ao do tomador, sem tomador, NT 004 sem `IBSCBS`.
    - `nfse-pdf::testes`: destinatário da NT 009 no DANFSe.
  - Verificar: `just test -p nfse-xml`, `just test -p nfse-core`, `just test -p nfse-pdf`

- [x] **T3** — Regras puras do Receita Saúde
  - Requisitos: R1 (validação), R10, R11, R15
  - Arquivos: `crates/nfse-core/src/receita_saude.rs` (novo), `crates/nfse-core/src/texto.rs` (`sem_acento`), `crates/nfse-core/src/lib.rs`
  - Teste: `receita_saude::testes`:
    - CA1: linha exata com CRLF;
    - CA2: CPF do pagador e do beneficiário;
    - CA3: desconto incondicionado;
    - CA4: descrição ASCII, sem quebras, com 255 caracteres e 16 campos;
    - CA5: partes de 1000 linhas e nomes por ano;
    - CA17: `de_campos` com campo sozinho, CPF inválido e registro com 16 caracteres;
    - valor no teto e acima dele.
  - Verificar: `just test -p nfse-core`

- [x] **T4** — Banco: migração 0012, ajustes da `dps`, empresa, recorrência e transferência
  - Requisitos: R1, R2, R3 (recorrência), R7, R12, R16
  - Arquivos:
    - `crates/nfse-db/migrations/0012_receita_saude.sql` (novo, CRLF);
    - `crates/nfse-db/src/ajustes.rs` (`dps_pago_em`, `dps_receita_saude_exportada_em`);
    - `crates/nfse-db/src/empresas.rs`;
    - `crates/nfse-db/src/recorrencias.rs`;
    - `crates/nfse-db/src/transferencia.rs`.
  - Teste:
    - `ajustes::testes`: banco novo e banco antigo recebem as colunas; idempotente;
    - `empresas::testes`: cadastra e lê a seção; empresa sem a seção fica `None`;
    - `recorrencias::testes`: o beneficiário volta igual;
    - `transferencia::testes`: CA18 e pacote antigo sem os campos.
  - Verificar: `just test -p nfse-db`

- [x] **T5** — Emissão com beneficiário e data do pagamento
  - Requisitos: R3, R5, R7
  - Arquivos:
    - `crates/nfse-emissor/src/lib.rs` (`PedidoEmissao`, `validar_com`, `emitir`, `emitir_recorrencia`);
    - `crates/nfse-emissor/src/montagem.rs`;
    - `crates/nfse-emissor/src/substituicao.rs` e `copia.rs` (refazer e substituir);
    - `crates/nfse-db/src/dps.rs` (`registrar_pagamento`).
  - Teste: `nfse-emissor::testes`:
    - CA11: cada caso recusado sem reservar número;
    - CA13: sem data, `pago_em` é a data de emissão;
    - CA15: recorrência leva o beneficiário;
    - a substituta herda a data da original;
    - empresa sem Receita Saúde recusa a data.
  - Verificar: `just test -p nfse-emissor`

- [x] **T6** — Planilha com beneficiário e data do pagamento
  - Requisitos: R3, R7
  - Arquivos: `crates/nfse-emissor/src/planilha.rs` (colunas e sinônimos), `crates/nfse-emissor/src/importacao.rs` (`ItemImportado`, `pedido`, `resolver`)
  - Teste: `importacao::testes` e `planilha::testes`:
    - CA14: as colunas preenchidas levam o beneficiário; CPF inválido dá erro na linha;
    - o modelo de planilha é lido de volta.
  - Verificar: `just test -p nfse-emissor`

- [x] **T7** — Sugestão de beneficiários e alteração da data do pagamento
  - Requisitos: R6, R7
  - Arquivos: `crates/nfse-db/src/dps.rs` (`beneficiarios_anteriores`, `definir_data_pagamento`)
  - Teste: `dps::testes`:
    - CA12: B1 e B2 do tomador T, sem outros tomadores nem outras empresas;
    - CA13: a data nova é gravada, e `nfse.xml` e `xml_sha256` não mudam;
    - nota não autorizada recusa a alteração.
  - Verificar: `just test -p nfse-db`

- [x] **T8** — Motor da exportação: prévia, gravação e marcação
  - Requisitos: R8, R9, R12, R13, R14, R15
  - Arquivos:
    - `crates/nfse-emissor/src/receita_saude.rs` (novo);
    - `crates/nfse-db/src/dps.rs` (`notas_receita_saude`, `marcar_exportadas_receita_saude`);
    - `crates/nfse-emissor/src/lib.rs` (módulo).
  - Teste: `receita_saude::testes`:
    - CA5: 2.053 notas viram 4 arquivos, dentro de 2 s;
    - CA6: cada nota de fora sai com o seu motivo;
    - CA7: a segunda exportação pula as já exportadas; com a opção, entram com aviso;
    - CA8: com a pasta sem permissão de gravação, nada é marcado;
    - CA13: a exportação usa a data alterada;
    - CA19: nota exportada e depois cancelada aparece com o aviso;
    - CA20: arquivo existente sem `sobrescrever` não é gravado;
    - período sem notas dá prévia vazia.
  - Verificar: `just test -p nfse-emissor receita_saude`

- [x] **T9** — App: comandos, DTOs e telas de empresa, Emitir, recorrentes e planilha
  - Requisitos: R1, R2, R3, R6, R7
  - Arquivos:
    - `crates/app/src/comandos/receita_saude.rs` (novo: `ocupacoes_receita_saude`, `beneficiarios_anteriores`);
    - `crates/app/src/comandos/emissao.rs`, `empresas.rs`, `recorrencias.rs`, `planilha.rs`;
    - `crates/app/src/main.rs` (`generate_handler!`);
    - `crates/app/ui/index.html`;
    - `crates/app/ui/js/empresas.js`, `emitir.js`, `recorrentes.js`, `planilha.js`;
    - `crates/app/ui/estilo.css`.
  - Teste: testes dos DTOs em `comandos::emissao::testes` e `comandos::empresas::testes` (o pedido leva beneficiário e data). CA16 e CA17 conferidos no app.
  - Verificar: `just check` e `just run` em Homologação

- [x] **T10** — Telas de notas: data do pagamento e diálogo da exportação
  - Requisitos: R7, R8, R12, R13, R14, R15
  - Arquivos:
    - `crates/app/src/comandos/receita_saude.rs` (`definir_data_pagamento`, `previa_receita_saude`, `exportar_receita_saude`);
    - `crates/app/src/comandos/notas.rs` (`NotaDto`);
    - `crates/app/src/main.rs`;
    - `crates/app/ui/index.html`;
    - `crates/app/ui/js/notas.js`, `receita_saude.js` (novo);
    - `crates/app/ui/estilo.css`.
  - Teste: conversão dos DTOs da prévia em `comandos::receita_saude::testes`. Diálogo conferido no app (pasta, prévia, sobrescrita).
  - Verificar: `just check` e `just run` em Homologação

- [x] **T11** — Documentação e fechamento da spec
  - Requisitos: todos (documentação)
  - Arquivos:
    - `CHANGELOG.md` (`## Não publicado`);
    - documento de uso dono do assunto (lista no `README.md`);
    - `docs/arquitetura.md` (módulo de exportação, sem integração externa);
    - `docs/specs/0009-exportacao-receita-saude/spec.md` (status `implementada`);
    - `docs/specs/README.md`.
  - Teste: — (documento)
  - Verificar: `just check`

## Notas de desvio
<!-- T#: o que mudou em relação ao plano e por quê -->
- T5: as funções de banco do Receita Saúde (`registrar_pagamento`, `pago_em`, `data_pagamento_da_nfse` e, nas próximas tarefas, as da T7 e da T8) ficam num módulo novo, `crates/nfse-db/src/receita_saude.rs`, e não em `dps.rs`, que já é grande.
- T8: a prévia não tem um item separado "acima do teto" além dos de fora: o motivo `AcimaDoTeto` entra na lista das notas de fora, como os demais do R9. Nota em situação sem NFS-e válida (encerrada, por exemplo) não aparece na prévia.
- T10: o diálogo da exportação fica em `ui/js/receita_saude.js` e recebe de `notas.js` a função que recarrega a lista, para não haver import circular entre os dois módulos.
