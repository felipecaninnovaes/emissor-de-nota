---
title: "Produção Restrita só aceita o leiaute 1.02 desde dez/2026: a NT 009 passou a enviar versao 1.02"
author: Felipe
date: 2026-12-11
branch: fix/leiaute-1-02-na-producao-restrita
cost: { minutes: 12, tokens: 180857 }
id: l-537bb0d2
scope: repo
status: active
src: agent
---

## Decided
A versão do leiaute deixou de ser constante e passou a seguir o leiaute da DPS: NT 009 = 1.02, NT 004 = 1.01. Vale para a DPS, para o pedido de cancelamento (versão do leiaute escolhido no ambiente) e para a coluna `versao_leiaute` gravada na reserva. A NT 009 1.01 foi substituída, não mantida como terceira opção: a Restrita só aceita 1.02 e o ambiente 1.01 da Produção é NT 004 + NT 007.

## Tried and ruled out
Trocar entre NT 009 e NT 004 em Configurações: com E1235 citando `TVerNFSe` / "The value '1.01' is invalid", a ordem dos campos não importa; é o atributo `versao`. Baixar os zips do gov.br por curl: dá 403; o usuário baixa pelo navegador.

## Watch out
O pacote 1.02 (08/12/2026) muda a estrutura da chave de acesso: depois de AnoMes vêm a série (5) e um código alfanumérico (4) antes do DV. Chaves fictícias nos testes precisam respeitar os padrões dos dois pacotes (o 1.01 de 27/07 aceita letras só nas posições 7 a 20). `gAjusteBCLocImoveis` caiu de 1.000 para 10. A Produção tem um segundo ambiente no 1.02 cuja URL o app ainda não usa: escolher NT 009 na Produção envia 1.02 ao ambiente 1.01.

In the code: `LeiauteDps::versao` (nfse-core/src/modelo.rs), `Xml::raiz` recebe a versão (nfse-xml/src/escrita.rs), `PedidoCancelamento.leiaute`, pacote `xsd/v1.02-prodrest-20261208` (idêntico ao de Produção `esquemas-xsd-v1.02-20261208.zip`).
