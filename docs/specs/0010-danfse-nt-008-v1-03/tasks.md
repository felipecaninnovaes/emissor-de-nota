# 0010 — Tarefas

Cada tarefa: um commit, `just check` verde ao terminar, um teste que a prova. Toda tarefa que muda o `Debug` do `Danfse` regrava a fixação (`NFSE_PDF_REGRAVAR_FIXACAO=1 just test danfse_da_nfse_exemplo_nao_muda`) e confere o diff do `.danfse.txt` (CA19).

- [x] **T1** — Título "DANFSe v2.1" e rótulos novos
  - Requisitos: R1, R2 (rótulos), R4, R5
  - Arquivos:
    - `crates/nfse-pdf/src/lib.rs` (`cabecalho`, rótulos do IBS/CBS e do ISSQN);
    - `crates/nfse-pdf/src/dados.rs` (`totais_aproximados`);
    - `crates/nfse-pdf/src/testes.rs`, fixação;
    - `CHANGELOG.md` (linha "DANFSe no modelo v2.1 (NT 008 v1.03): …", completada nas tarefas seguintes).
  - Teste:
    - `danfse_continua_com_qr_e_titulo`: CA1 ("DANFSe v2.1" presente, "DANFSe v2.0" ausente);
    - `rotulos_da_v2_1`: rótulos do CA2 e CA6;
    - `totais_aproximados_do_simples`: CA7;
    - ajustar `le_os_campos_da_nfse` e `corte_das_informacoes_complementares_preserva_os_totais`.
  - Verificar: `just test -p nfse-pdf`

- [x] **T2** — "Ajustes da Base de Cálculo" como a soma da NT
  - Requisitos: R3
  - Arquivos: `crates/nfse-pdf/src/dados.rs` (`centavos`, `de_centavos`, `totais`, `ibs_cbs`, `Sefin::previa`), `crates/nfse-pdf/src/lib.rs`, testes, fixação
  - Teste:
    - CA2 (R$ 44,25), CA3 (negativo sem sinal), CA4 ("-"), CA5 (locação usa `vCalcAjusteBCLocImoveis`);
    - campo fora do formato ignorado; prévia com "-";
    - adaptar `danfse_locacao_le_o_ajuste_calculado_pela_sefin`; `centavos("-1.50")` em `formatos`.
  - Verificar: `just test -p nfse-pdf`

- [x] **T3** — Obra e imóvel nas Informações Complementares
  - Requisitos: R7, R8
  - Arquivos: `crates/nfse-pdf/src/dados.rs` (`complementares`), testes
  - Teste:
    - CA10 (obra com `cObra`, `cCIB` e `inscImobFisc`; também `CEP` e `cEndPost`);
    - CA11 (imóvel sem `gLocacao`, com CEP direto e em `gUnidImob`; locação 99.03 com o texto de `previa_locacao_mostra_imovel_unidades_e_ajustes` inalterado).
  - Verificar: `just test -p nfse-pdf`

- [x] **T4** — Abreviação do `xInfComp` antes dos outros campos
  - Requisitos: R6
  - Arquivos: `crates/nfse-pdf/src/dados.rs` (`abreviar_inf_cont`, `complementares`, `Danfse::inf_cont`), `crates/nfse-pdf/src/lib.rs` (Informações Complementares no desenho), testes, fixação
  - Teste:
    - CA8 e CA9 (dados);
    - desenho com caixa pequena: "NFS-e Subst.:" e "Núm. Ped.:" inteiros, "Inf. Cont.:" terminando em "...", totais na última linha.
  - Verificar: `just test -p nfse-pdf`

- [x] **T5** — Campos e bloco do Simples Nacional
  - Requisitos: R9, R10, R11, R12, R13
  - Arquivos: `crates/nfse-pdf/src/dados.rs` (`SimplesNacional`, `regime_apuracao_ibscbs_sn`, `atividade_sn`), `crates/nfse-pdf/src/lib.rs` (`desenhar`, `renderizar`, `Registro::fundo`), testes, fixação
  - Teste:
    - CA12 (`regApIBSCBSSN` = 1 e ausente);
    - CA13 (`cAtvSN` presente e ausente);
    - CA14 (fixture ME/EPP: bloco com "-" e sem a linha das alíquotas);
    - CA15 (os cinco valores formatados);
    - CA16 (`opSimpNac` = 1 sem bloco);
    - CA17 (ME/EPP com `cAtvSN`, tomador, destinatário e intermediário completos, descrição e informações longas: uma página e `fundo` ≤ `RODAPE`).
  - Verificar: `just test -p nfse-pdf`

- [x] **T6** — Prévia no modelo v2.1
  - Requisitos: R14
  - Arquivos: `crates/nfse-pdf/src/testes.rs` (e o que o teste mostrar que falta)
  - Teste: CA18 (prévia de ME/EPP com "SIMPLES NACIONAL", "Ajustes da Base de Cálculo", "Total de Ajustes (Deduções/Reduções)" e o título "Prévia da NFS-e — sem valor fiscal").
  - Verificar: `just test -p nfse-pdf`

- [x] **T7** — Documentação do DANFSe v2.1
  - Requisitos: R15
  - Arquivos: `docs/fiscal.md` (DANFSe: v2.1, NT 008 v1.03, bloco do Simples, abreviação do `xInfComp`, ajustes da base), `docs/arquitetura.md`; spec com `Status: implementada` e tarefas marcadas
  - Teste: — (documento); conferir com `grep` que não sobra "DANFSe v2.0" fora do histórico
  - Verificar: `just check`

## Notas de desvio
<!-- T#: o que mudou em relação ao plano e por quê -->
- T4: o limite das Informações Complementares nos dados passou de 1.997 para os 2.000 caracteres do campo (com as reticências). No desenho, quando a abreviação basta, os totais aproximados saem inteiros no fim, mas não necessariamente numa linha só deles.
- T5: `desenhar` passou de 300 linhas com os blocos novos e foi dividida por bloco (`partes`, `servico`, `tributacao_municipal`, `tributacao_federal`, `tributacao_ibs_cbs`, `simples_nacional`, `valor_total`), sem mudar o desenho.
- T6: a prévia já saía no modelo v2.1 depois da T5; a tarefa ficou só com o teste do CA18.
