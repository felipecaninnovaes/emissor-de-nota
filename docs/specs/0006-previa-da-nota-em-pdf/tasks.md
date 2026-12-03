# 0006 — Tarefas

Cada tarefa: um commit, `just check` verde ao terminar, um teste que a prova.

- [x] **T1** — Fixar o DANFSe atual antes da refatoração
  - Requisitos: — (CA12)
  - Arquivos: `crates/nfse-pdf/src/dados.rs`, `crates/nfse-pdf/tests/fixtures/nfse-exemplo.danfse.txt`
  - Teste: `dados::testes::danfse_da_nfse_exemplo_nao_muda`
  - Verificar: `just test -p nfse-pdf`

- [x] **T2** — `dados`: camada `Sefin`, `montar` e `ler_previa`
  - Requisitos: R4, R5, R7, R8, R10, R11
  - Arquivos: `crates/nfse-pdf/src/dados.rs`
  - Teste: `dados::testes::ler_previa_*` (CA9: município e descrição do `cTribNac`; CA11: CST e `cClassTrib` presentes, IBS/CBS "-"; R5: número, chave e situação "-"), `dados::testes::endereco_do_emit_*` (com e sem `enderNac`); a fixação da T1 continua verde
  - Verificar: `just test -p nfse-pdf`

- [x] **T3** — Desenho da prévia e `gerar_previa`
  - Requisitos: R4, R5, R6
  - Arquivos: `crates/nfse-pdf/src/lib.rs`, `crates/nfse-pdf/src/testes.rs`
  - Teste: `testes::previa_*`
    - CA4: `%PDF-`; tomador, descrição e valor no registro
    - CA5: "PRÉVIA" e "sem valor fiscal", sem "DANFSe v2.0" nem o aviso de autenticidade, QR não desenhado
    - CA6: rodapé com a data e hora dadas e o aviso
    - sem tomador e com descrição de 2.000 caracteres
    - o DANFSe continua com QR
  - Verificar: `just test -p nfse-pdf`

- [x] **T4** — `valores::estimar`, usado pela revisão e por `valor_liquido`
  - Requisitos: R9
  - Arquivos: `crates/nfse-emissor/src/valores.rs`, `crates/nfse-emissor/src/lib.rs`, `crates/nfse-emissor/src/montagem.rs`, `crates/app/src/comandos/emissao.rs`
  - Teste: `valores::testes::*` (CA10: ISS retido, retenções federais, desconto incondicionado, Simples com ISS no DAS); testes de `montagem` sobre `{valor_liquido}` continuam verdes
  - Verificar: `just test -p nfse-emissor` e `just test -p emissor-nfse`

- [x] **T5** — `ultima_nfse_autorizada` e `Emissor::previa_pdf`
  - Requisitos: R2, R7, R8, R11
  - Arquivos: `crates/nfse-db/src/dps.rs`, `crates/nfse-emissor/src/previa.rs`, `crates/nfse-emissor/src/lib.rs`, `crates/nfse-emissor/src/testes.rs`
  - Teste: `testes::previa_*`
    - CA2: número, DPS, notas e auditoria iguais e Sefin sem chamada
    - CA7: endereço do `emit`; sem nota, "-"
    - CA8: nota só no outro ambiente, "-"
    - CA4: NT 004 e NT 009
    - emissor sem pasta de saída
  - Verificar: `just test -p nfse-db` e `just test -p nfse-emissor previa`

- [x] **T6** — Comando `gerar_previa_pdf`
  - Requisitos: R2, R3
  - Arquivos: `crates/app/src/comandos/emissao.rs`, `crates/app/src/comandos/dialogo.rs`, `crates/app/src/main.rs`
  - Teste: `comandos::emissao::testes::nome_sugerido` (CNPJ, CPF, `sem-tomador`, data)
  - Verificar: `just test -p emissor-nfse`

- [x] **T7** — Interface, CHANGELOG e documentação
  - Requisitos: R1, R3
  - Arquivos: `crates/app/ui/index.html`, `crates/app/ui/js/emitir.js`, `CHANGELOG.md`, `docs/usuario.md`, `docs/fiscal.md`
  - Teste: manual no app (`just run`; sem emissão):
    - CA1: com erro de conferência, "Prévia em PDF" fica desabilitado
    - CA3: cancelar o "Salvar como" não grava nada nem mostra erro
    - prévia gravada e aberta no visualizador; nome sugerido com o documento do tomador ou `sem-tomador`
    - pedido alterado depois da revisão passa pela mesma guarda do "Confirmar emissão"
    - duas prévias seguidas com pedidos diferentes refletem cada pedido
  - Verificar: `just check`

- [x] **T8** — Fechamento da spec
  - Requisitos: —
  - Arquivos: `docs/specs/0006-previa-da-nota-em-pdf/spec.md` (status `implementada`, histórico), `docs/arquitetura.md` (o `nfse-pdf` lê DPS + `Complemento`; fluxo da prévia)
  - Verificar: `just check`

## Notas de desvio
<!-- T#: o que mudou em relação ao plano e por quê -->
- T2: o `Complemento` ganhou `codigo_incidencia` (a DPS não traz `cLocIncid`; o emissor informa o município de incidência para a R8), e o prestador vai em `DadosPrestador`. A prévia também deixa o nDPS em "-" (R5).
- T4: `estimar` recebe os `Valores` da DPS (e não a `Dps`), porque a montagem calcula `{valor_liquido}` antes de a DPS existir. Um caso de borda muda: ISS retido com alíquota numa operação não tributável (imunidade, exportação, não incidência) antes descontava o ISS do `{valor_liquido}` e agora dá "não pode ser calculado", como a revisão já tratava (sem ISS fora da operação tributável).
- T5: a incidência da prévia é o município da empresa quando o serviço é prestado nele; fora dele fica em traço, porque quem decide (exceções do art. 3º da LC 116) é a Sefin. Falha de fonte ou do desenho vira `ErroEmissao::Pdf`, variante nova. Os testes conferem endereço, municípios e incidência pelo `Complemento` (`montar_previa`, `pub(crate)`).
- T6: o comando solta a guarda do emissor antes do "Salvar como", para o diálogo aberto não segurar o emissor; o diálogo começa na pasta de saída, se houver.
- T7: a guarda de pedido alterado virou `revisaoAindaVale`, usada pelos dois botões, com a mensagem "revise a nota de novo" (sem "antes de emitir"). O roteiro manual foi validado pelo usuário no app.
- Revisão (/review): corrige o desvio da T4. Fora da operação tributável o ISS retido é zero, não desconhecido: o `{valor_liquido}` é calculado sem ISS, em vez de barrar a emissão com a orientação de informar uma alíquota que o serviço já tinha. E a prévia deixa o total retido e o líquido em "-" quando o ISS é retido numa operação tributável sem alíquota, como a revisão da tela (R9).
- Revisão (/review), sugestões: `arquivo::gravar` usa o temporário `<nome>.gravando` (não sobrescreve um `.tmp` do usuário) e o apaga se a gravação falhar; o botão "Prévia em PDF" volta desabilitado se a revisão foi refeita com erro enquanto o "Salvar como" estava aberto.
