# 0006 — Prévia da nota em PDF

- **Status:** implementada <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe CN
- **Data:** 2026-12-02
- **ADRs relacionados:** —

## Contexto e problema
Algumas empresas atendidas pelo escritório querem ver a nota antes da emissão, para conferir tomador, descrição e valores. Nem o portal nacional nem o Emissor Web geram uma prévia. Hoje o operador só tem a revisão na tela Emitir, que não se manda ao cliente, ou emite e depois cancela ou substitui a nota se algo estiver errado.

O app já monta a DPS sem reservar número (`previa_dps` → `Emissor::validar`) e o `nfse-pdf` já desenha o DANFSe. Mas o `nfse-pdf` só lê o XML da NFS-e autorizada (`infNFSe`). Parte do DANFSe vem só da Sefin:
- número, chave e QR;
- nome e endereço do prestador (grupo `emit`);
- nomes dos municípios;
- descrição do código de tributação;
- base, ISS apurado, total retido e líquido;
- valores de IBS/CBS.

## Objetivos
- Gerar, na revisão da tela Emitir, um PDF com o leiaute do DANFSe, montado com a DPS como ela sairia, para o operador mandar ao cliente.
- Deixar evidente que o PDF não é nota fiscal.

## Fora de escopo
- Prévia em PDF na planilha, no lote ou a partir de notas já emitidas.
- Enviar a prévia por e-mail pelo app (modelo de e-mail próprio).
- Endereço do prestador no cadastro da empresa (campo novo ou migração).
- Calcular IBS/CBS localmente.
- Mostrar o próximo número provável da DPS.
- Guardar a prévia no banco ou na pasta de saída das notas.
- Mudar o DANFSe da nota autorizada, de qualquer forma.

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | Na revisão da tela Emitir há o botão "Prévia em PDF". Ele fica desabilitado enquanto a conferência tiver erros (as mesmas condições do "Confirmar emissão"). | obrigatório |
| R2 | O botão gera a prévia a partir da DPS montada pela mesma conferência da emissão (`Emissor::validar`), com as opções da revisão (reter nesta nota, limites). Não reserva número, não grava nada no banco e não envia nada à Sefin. | obrigatório |
| R3 | O app abre o diálogo "Salvar como", com um nome sugerido `Previa-<CNPJ ou CPF do tomador, ou sem-tomador>-<AAAA-MM-DD>.pdf`, grava o PDF no caminho escolhido e o abre no visualizador do sistema. Se o diálogo for cancelado, nada é gravado. | obrigatório |
| R4 | O PDF segue o leiaute do DANFSe v2.0. Os campos que estão na DPS saem como no DANFSe da nota autorizada: tomador, intermediário, serviço, descrição, competência, série, data da DPS, regime, tributação municipal e federal informada, descontos, retenções, informações complementares e totais aproximados. | obrigatório |
| R5 | No lugar de "DANFSe", o título diz "Prévia da NFS-e — sem valor fiscal". A página tem a marca d'água "PRÉVIA" e não leva QR code, chave de acesso nem o texto de autenticidade. O número da NFS-e, o número da DPS, a data de processamento, a situação e o ambiente gerador ficam "-". | obrigatório |
| R6 | O rodapé traz a data e a hora de geração da prévia e o aviso de que os valores são estimados e de que os definitivos são os da NFS-e autorizada. | obrigatório |
| R7 | Os dados do prestador (nome, IM, fone, e-mail) vêm do cadastro da empresa. O endereço vem do grupo `emit` da última NFS-e autorizada da empresa no mesmo ambiente. Sem nota anterior, o endereço fica "-". | obrigatório |
| R8 | O nome dos municípios de emissão, prestação e incidência vem da tabela IBGE embutida (`nfse_core::municipios`). A descrição do código de tributação nacional vem da lista embutida (`nfse_core::lista_servicos`). | obrigatório |
| R9 | A base de cálculo, a alíquota, o ISS apurado, o total retido e o valor líquido são estimados no backend, por uma função do `nfse-emissor` que a revisão da tela Emitir (`previa_dps`) também passa a usar. Os mesmos dados mostram os mesmos valores na tela e no PDF. | obrigatório |
| R10 | Os valores de IBS/CBS (base, alíquotas efetivas, valores, totais) ficam "-". CST, classificação tributária e indicador de operação aparecem como na DPS. | obrigatório |
| R11 | A geração do PDF não monta nenhum XML de NFS-e. O `nfse-pdf` lê o XML da DPS (`infDPS`) e recebe à parte o que a Sefin preencheria. | obrigatório |

## Critérios de aceite
- **CA1 (R1)** — Dada uma revisão com erros de conferência, quando a tela é exibida, então "Prévia em PDF" fica desabilitado.
- **CA2 (R2)** — Dado um pedido válido, quando a prévia é gerada, então o próximo número da série da empresa continua o mesmo e não há DPS, nota nem auditoria nova no banco.
- **CA3 (R3)** — Dado o diálogo cancelado, quando o usuário fecha sem escolher arquivo, então nenhum arquivo é gravado e nenhum erro aparece.
- **CA4 (R4, R11)** — Dado o XML de uma DPS válida (NT 004 e NT 009), quando `nfse-pdf` gera a prévia, então o resultado começa com `%PDF-` e contém o nome do tomador, a descrição do serviço e o valor do serviço.
- **CA5 (R5)** — Dada a prévia gerada, então o texto do PDF contém "PRÉVIA" e "sem valor fiscal", não contém "DANFSe" no título nem o texto de autenticidade, e nenhuma imagem de QR code é desenhada.
- **CA6 (R6)** — Dada a prévia gerada num instante conhecido, então o rodapé mostra essa data e hora e o aviso de valores estimados.
- **CA7 (R7)** — Dada uma empresa com uma NFS-e autorizada no ambiente, quando a prévia é gerada, então o endereço do prestador é o do `emit/enderNac` dessa nota. Dada uma empresa sem nota, então o endereço sai "-".
- **CA8 (R7)** — Dada uma empresa com nota autorizada só no outro ambiente, quando a prévia é gerada, então o endereço sai "-".
- **CA9 (R8)** — Dada uma DPS com cLocPrestacao de São Paulo, então o local de prestação aparece como "São Paulo / SP", e a descrição do cTribNac aparece por extenso.
- **CA10 (R9)** — Dados pedidos com ISS retido, retenções federais, desconto incondicionado e Simples com ISS no DAS, quando a revisão e a prévia são calculadas, então base, ISS, total retido e líquido são iguais nas duas.
- **CA11 (R10)** — Dada uma DPS com grupo IBSCBS, então CST e cClassTrib aparecem e os valores de IBS/CBS saem "-".
- **CA12 (invariante)** — Dado o XML de uma NFS-e autorizada dos testes existentes, quando o DANFSe é gerado, então ele continua igual ao de antes da mudança (mesmos testes do `nfse-pdf` passando).

## Casos de borda e erros
- Fontes do sistema não encontradas: a prévia mostra o mesmo erro que o DANFSe mostraria e não grava arquivo. A prévia não depende da pasta de saída configurada: as fontes são carregadas mesmo sem ela.
- Sem tomador: o bloco do tomador sai com a mensagem do DANFSe para tomador não identificado. O nome sugerido usa `sem-tomador`.
- Descrição longa (até 2.000 caracteres): mesma quebra e corte do DANFSe.
- Falha ao gravar no caminho escolhido (sem permissão, arquivo aberto): erro com o caminho, sem fechar a revisão.
- Falha ao abrir o visualizador: o arquivo continua gravado e aparece um aviso com o caminho.
- Gerar a prévia várias vezes, mudando o pedido entre elas: cada uma reflete o pedido daquele momento. Nada fica guardado.
- O `emit` da última nota não tem `enderNac` (endereço no exterior ou nota antiga): o endereço sai "-".

## Invariantes (o que não pode mudar)
- O DANFSe da nota autorizada, cancelada ou substituída continua igual (`gerar_danfse` e seus testes).
- As garantias de emissão: a prévia não reserva número, não grava DPS e não chama a Sefin.
- A validação continua só em `Emissor::validar`; a prévia não tem conferência própria.
- O XML da DPS gerado para emissão não muda.
- Os valores mostrados hoje pela revisão da tela Emitir não mudam com a extração do cálculo (R9).

## Restrições
- Regras fiscais e cálculos no backend: a interface só pede o PDF e mostra o resultado.
- Comando Tauri novo em `crates/app/src/comandos/emissao.rs`, registrado no `generate_handler!` e protegido pelo `emissor!`.
- O XML só é gerado no `nfse-xml`. A prévia não grava XML em disco.
- Privacidade: o PDF só vai para o caminho escolhido pelo usuário. Nada de dados do tomador em log.
- A renderização roda fora do executor assíncrono (`spawn_blocking`), como o DANFSe.

## Questões em aberto
- [x] Texto do aviso do rodapé, aprovado: "Prévia gerada em DD/MM/AAAA HH:MM. Documento sem valor fiscal; valores estimados. Os valores definitivos são os da NFS-e autorizada pela Sefin."

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-02 | Rascunho | Pedido de empresas que querem conferir a nota antes da emissão |
| 2026-12-02 | Aprovada, com o texto do rodapé da proposta | Revisão do usuário |
| 2026-12-03 | Implementada | Tarefas T1 a T8 concluídas; roteiro manual validado pelo usuário no app. Desvios em [tasks.md](tasks.md): o município de incidência só aparece quando o serviço é prestado no município da empresa (fora dele, quem decide é a Sefin); e o `{valor_liquido}` deixa de descontar o ISS retido em operação não tributável, como a revisão já fazia. Na revisão final, o PDF passou a deixar o total retido e o líquido em "-" com ISS retido sem alíquota |
