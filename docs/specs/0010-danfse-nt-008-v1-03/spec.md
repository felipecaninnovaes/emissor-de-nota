# 0010 — DANFSe padrão na NT 008 v1.03

- **Status:** implementada <!-- rascunho | aprovada | implementada | abandonada -->
- **Autor:** Felipe
- **Data:** 2026-12-11
- **ADRs relacionados:** —

## Contexto e problema
A NT 008 (Especificações Técnicas do DANFSe) saiu na versão 1.03, de 02/12/2026. Ela atualiza o DANFSe padrão (que passa a se chamar "DANFSe v2.1") com campos próprios do Simples Nacional e ajustes pontuais, e cria o DANFSe Especial para os novos fatos geradores do IBS/CBS. O PDF fica em `docs/referencias/nt-008-se-cgnfse-danfse-v1-03.pdf`.

O `nfse-pdf` segue a v1.02 ("DANFSe v2.0"). Quem imprime ou envia o DANFSe recebe um documento fora do modelo vigente:

- o título ainda diz "DANFSe v2.0";
- "Exclusões e Reduções da Base de Cálculo" do IBS/CBS mostra só `vCalcAjusteBCLocImoveis`, e não a soma que a NT define (o campo já estava errado na v1.02);
- o total aproximado de tributos do Simples sai como "Simples Nacional: X%", e não como "Alíquota no Simples Nacional: X%";
- quando as Informações Complementares não cabem, o corte é pelo fim do texto, e a NT só permite abreviar o `xInfComp`;
- a obra aparece como "Cod. Obra:", sem CIB nem CEP, no lugar do formato "Inf. Obra - ...";
- faltam a coluna "Reg. Apur. Tributária pelo SN para IBS/CBS", a linha "Código da Atividade do Simples Nacional" e o bloco "Simples Nacional".

Os campos novos do Simples Nacional (`regApIBSCBSSN`, `cAtvSN`, `vReceitaBrutaSN` e o grupo `gTribSN`) não existem no XSD v1.02 de 08/12/2026, o mais recente em `xsd/`. Esta spec deixa o leiaute pronto e lê as tags pelos nomes da NT; enquanto a Sefin não as preencher, saem com traço ou a linha é suprimida, conforme as notas da NT.

## Objetivos
- DANFSe da NFS-e autorizada e prévia (spec 0006) no modelo do Anexo I da NT 008 v1.03.
- Campos do Simples Nacional preenchidos sozinhos quando a Sefin passar a enviá-los, sem nova mudança de leiaute.

## Fora de escopo
- DANFSe Especial (seção 3 e Anexo II da NT) para os novos fatos geradores, inclusive a locação 99.03/99.04: outra spec. Até lá, essas notas continuam no modelo padrão, com os dados da locação nas Informações Complementares como hoje.
- Enviar `regApIBSCBSSN` e `cAtvSN` na DPS: dependem de leiaute novo da NT 009 e do XSD correspondente.
- Canhoto (item 2.1.14): continua sem ser impresso (bloco opcional).
- Mudanças de fonte, margem, posição do QR Code ou de outros blocos que a v1.03 não alterou.

## Requisitos
| ID | Requisito | Prioridade |
|---|---|---|
| R1 | O cabeçalho do DANFSe da NFS-e autorizada deve trazer "DANFSe v2.1" no lugar de "DANFSe v2.0" (item 2.4.3). | obrigatório |
| R2 | No bloco Tributação IBS/CBS, os rótulos devem ser "Ajustes da Base de Cálculo" e "Base de Cálculo Após Ajustes". | obrigatório |
| R3 | "Ajustes da Base de Cálculo" deve ser a soma de `vDescIncond` (DPS), `vCalcAjusteBCIBSCBS` ou, na falta, `vCalcAjusteBCLocImoveis`, `vISSQN`, `vPis`, `vCofins` e `vAjusteBCIBSCBSComExt`, considerando só os presentes no XML, exibida sem sinal (valor absoluto); traço se nenhum vier ou se a NFS-e não tiver o grupo `IBSCBS` da Sefin (nota sem IBS/CBS). | obrigatório |
| R4 | No bloco Tributação Municipal (ISSQN), o rótulo deve ser "Total de Ajustes (Deduções/Reduções)", com a mesma origem de valor de hoje. | obrigatório |
| R5 | Nos totais aproximados, a nota com `pTotTribSN` deve exibir "Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Alíquota no Simples Nacional: X%" (nota 12). | obrigatório |
| R6 | Nas Informações Complementares, quando o texto passar do limite, o `xInfComp` (Inf. Cont.) deve ser abreviado com "..." antes de qualquer outro campo; só se o texto ainda não couber com o `xInfComp` reduzido a nada, o restante é cortado pelo fim, como hoje. Os totais aproximados continuam sempre inteiros no fim. | obrigatório |
| R7 | Os dados do grupo `obra` devem sair nas Informações Complementares como "Inf. Obra - Cód. Obra: …", "Inf. Obra - CIB: …", "Inf. Obra - CEP: …" e "Inf. Obra - CEP Ext.: …" (só os presentes), e a inscrição imobiliária como "Insc. Imob.: …" (nota 9). | obrigatório |
| R8 | Os dados do grupo `IBSCBS/imovel` sem `gLocacao` devem sair como "Inf. Imóvel - CIB: …" e "Inf. Imóvel - CEP: …", com a inscrição imobiliária como "Insc. Imob.: …" (nota 10). Com `gLocacao`, o texto da locação continua como hoje. | obrigatório |
| R9 | A linha do prestador com o Simples Nacional deve ter três campos: "Simples Nacional na Data de Competência", "Regime de Apuração Tributária pelo SN" e "Reg. Apur. Tributária pelo SN para IBS/CBS" (`prest/regTrib/regApIBSCBSSN`, até 40 caracteres), este com traço quando ausente. | obrigatório |
| R10 | O bloco Serviço Prestado deve ter a linha "Código da Atividade do Simples Nacional" (`serv/cServ/cAtvSN`, largura total, até 170 caracteres), entre a descrição do código de tributação e a descrição do serviço, suprimida quando o campo não vier (nota 6). | obrigatório |
| R11 | Entre Tributação IBS/CBS e Valor Total, deve haver o bloco "SIMPLES NACIONAL", com "Receita Bruta no Simples Nacional" (`IBSCBS/valores/vReceitaBrutaSN`) e a linha com "Alíq. Total do IBS no Simples Nacional", "Valor Apurado do IBS no Simples Nacional", "Alíq. da CBS no Simples Nacional" e "Valor Apurado da CBS no Simples Nacional" (`IBSCBS/totCIBS/gTribSN`: `pIBSSN`, `vIBSSN`, `pCBSSN`, `vCBSSN`). | obrigatório |
| R12 | O bloco "Simples Nacional" deve ser suprimido quando o prestador é não optante (`opSimpNac` = 1, item 2.3.3) e aparecer para MEI e ME/EPP, com traço nos campos ausentes. A linha das alíquotas e valores do IBS/CBS no SN é suprimida quando nenhum dos quatro campos vier (nota 6). | obrigatório |
| R13 | A altura que o bloco "Simples Nacional" e a linha do `cAtvSN` ocupam deve sair da área de Descrição do Serviço e Informações Complementares, mantendo o DANFSe em uma página (itens 2.2 e 2.3.3). | obrigatório |
| R14 | A prévia da nota (spec 0006) deve seguir os mesmos R2 a R13, salvo o valor de R3, que fica "-" como os outros valores de IBS/CBS da prévia (spec 0006, R10); o título dela continua "Prévia da NFS-e — sem valor fiscal". | obrigatório |
| R15 | `docs/fiscal.md`, `docs/arquitetura.md` e o comentário do crate devem citar o DANFSe v2.1 (NT 008 v1.03). | obrigatório |

## Critérios de aceite
Cada critério vira pelo menos um teste.

- **CA1 (R1)** — Dado a NFS-e de exemplo, quando o DANFSe é gerado, então o texto desenhado contém "DANFSe v2.1" e não contém "DANFSe v2.0".
- **CA2 (R2, R3)** — Dado uma NFS-e com `vDescIncond` 10,00, `vCalcAjusteBCIBSCBS` 20,00, `vISSQN` 5,00, `vPis` 1,65 e `vCofins` 7,60, quando os dados são lidos, então "Ajustes da Base de Cálculo" é "R$ 44,25" e os rótulos desenhados são "Ajustes da Base de Cálculo" e "Base de Cálculo Após Ajustes".
- **CA3 (R3)** — Dado uma NFS-e com `vAjusteBCIBSCBSComExt` negativo cuja soma total fica negativa, quando os dados são lidos, então o valor aparece sem o sinal de menos.
- **CA4 (R3)** — Dado uma NFS-e sem nenhum dos campos da soma, quando os dados são lidos, então "Ajustes da Base de Cálculo" é "-".
- **CA5 (R3)** — Dado uma nota de locação com `vCalcAjusteBCLocImoveis` e sem `vCalcAjusteBCIBSCBS`, quando os dados são lidos, então a soma usa `vCalcAjusteBCLocImoveis`.
- **CA6 (R4)** — Dado uma NFS-e com ISSQN e ajuste da base, quando o DANFSe é gerado, então o rótulo desenhado é "Total de Ajustes (Deduções/Reduções)".
- **CA7 (R5)** — Dado uma DPS com `pTotTribSN` 11.48, quando os dados são lidos, então os totais aproximados são "Totais Aproximados dos Tributos cfe. Lei nº 12.741/2012: Alíquota no Simples Nacional: 11,48%".
- **CA8 (R6)** — Dado um `xInfComp` longo o bastante para estourar o limite e uma NFS-e com chave substituída e número de pedido, quando os dados são lidos, então "NFS-e Subst.:", "Núm. Ped.:" e os totais aproximados aparecem inteiros e o trecho de "Inf. Cont.:" termina em "...".
- **CA9 (R6)** — Dado informações complementares que não cabem mesmo sem o `xInfComp`, quando os dados são lidos, então o texto é cortado pelo fim e ainda termina com os totais aproximados inteiros.
- **CA10 (R7)** — Dado uma DPS com `obra` contendo `cObra`, `cCIB` e `inscImobFisc`, quando os dados são lidos, então as Informações Complementares contêm "Inf. Obra - Cód. Obra:", "Inf. Obra - CIB:" e "Insc. Imob.:", e não contêm "Cod. Obra:".
- **CA11 (R8)** — Dado uma DPS com `IBSCBS/imovel` sem `gLocacao`, com CEP, quando os dados são lidos, então as Informações Complementares contêm "Inf. Imóvel - CEP:"; dado uma nota de locação 99.03, o texto da locação é igual ao de hoje.
- **CA12 (R9)** — Dado uma NFS-e com `regApIBSCBSSN` = 1, quando o DANFSe é gerado, então a linha do prestador mostra o rótulo "Reg. Apur. Tributária pelo SN para IBS/CBS" e a descrição do código; dado a NFS-e sem o campo, mostra "-".
- **CA13 (R10)** — Dado uma NFS-e com `cAtvSN`, quando o DANFSe é gerado, então aparece "Código da Atividade do Simples Nacional" com a descrição; dado uma NFS-e sem o campo, a linha não é desenhada.
- **CA14 (R11, R12)** — Dado uma NFS-e de ME/EPP (`opSimpNac` = 3) sem os campos do SN, quando o DANFSe é gerado, então aparece o bloco "SIMPLES NACIONAL" com "Receita Bruta no Simples Nacional" igual a "-" e sem a linha das alíquotas.
- **CA15 (R11, R12)** — Dado uma NFS-e de ME/EPP com `vReceitaBrutaSN` e `gTribSN` preenchidos, quando o DANFSe é gerado, então o bloco mostra os cinco valores formatados (R$ e %).
- **CA16 (R12)** — Dado uma NFS-e de não optante (`opSimpNac` = 1), quando o DANFSe é gerado, então o bloco "SIMPLES NACIONAL" não é desenhado.
- **CA17 (R13)** — Dado uma NFS-e de ME/EPP com descrição do serviço e informações complementares longas, quando o DANFSe é gerado, então o PDF tem uma página e nada é desenhado abaixo do rodapé.
- **CA18 (R14)** — Dado uma DPS de ME/EPP, quando a prévia é gerada, então ela traz o bloco "SIMPLES NACIONAL" e os rótulos novos de R2 e R4.
- **CA19** — O teste de fixação `danfse_da_nfse_exemplo_nao_muda` é atualizado e passa com os dados novos.

## Casos de borda e erros
- Campo da soma de R3 com valor fora do formato decimal: ignorado na soma, como os outros campos que não derrubam o DANFSe (`texto_fora_do_formato_nao_derruba`).
- `opSimpNac` ausente ou desconhecido: o bloco "Simples Nacional" aparece com traços (só o valor 1 suprime).
- Código desconhecido em `regApIBSCBSSN` ou `cAtvSN`: mostra o próprio código, como os outros campos de lista.
- `xInfComp` vazio e texto acima do limite: vale o corte pelo fim de R6.
- Tags do Simples Nacional com nome diferente quando o XSD sair: os campos ficam com traço e a leitura é ajustada em outra mudança (ver questões em aberto).

## Invariantes (o que não pode mudar)
- O DANFSe continua em uma única página A4, com as margens, fontes e bordas de hoje.
- Notas de locação 99.03/99.04 continuam com o mesmo texto da locação nas Informações Complementares.
- Os totais aproximados continuam inteiros no fim das Informações Complementares.
- Nenhuma mudança na DPS, na emissão, no banco ou na API de `nfse-pdf` (`gerar_danfse`, `gerar_previa`).
- Só se imprime o que está no XML (item 2.1); campo sem informação vira traço (nota 14).

## Restrições
- Mudança só no `nfse-pdf` e na documentação; sem dependência nova.
- Não altera a DPS nem o XML, então não precisa de teste com `xmllint` (a regra de mudança fiscal vale para `nfse-xml`, `nfse-emissor` e a montagem da DPS).
- Muda a nota impressa: entra no `CHANGELOG.md`, em `## Não publicado`.

## Questões em aberto
- [ ] Descrições das opções de `regApIBSCBSSN` (3 opções; a NT só dá o exemplo "IBS e CBS apurados pelo SN") e de `cAtvSN` (9 opções, 07 a 14 e 99): a tabela está no leiaute da NT 009, que ainda não saiu com esses campos. Até lá, mostra-se o código.
- [ ] Nomes e posições definitivos das tags do Simples Nacional: conferir quando a Sefin publicar o XSD que as inclui.
- [ ] Origem do "Total de Ajustes (Deduções/Reduções)" do ISSQN: a NT cita "vAjusteBCISSQN ou vCalcAjusteBCISSQN + vCalcAjusteBCIBSCBS". Fica a origem de hoje (R4) até confirmar se o `vCalcAjusteBCIBSCBS` deve entrar no ISSQN.

## Histórico de mudanças
| Data | Mudança | Motivo |
|---|---|---|
| 2026-12-11 | Criação | NT 008 v1.03 (02/12/2026) |
| 2026-12-11 | Status: implementada | T1 a T7 do tasks.md |
| 2026-12-12 | R3: traço sem o grupo `IBSCBS` da Sefin; R14: o valor de R3 fica "-" na prévia | Revisão: a soma aparecia em nota sem IBS/CBS, com o resto do quadro em traço; a prévia já seguia a spec 0006 (R10), mas isso não estava escrito |
