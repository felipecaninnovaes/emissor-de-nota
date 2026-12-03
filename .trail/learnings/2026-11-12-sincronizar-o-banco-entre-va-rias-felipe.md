---
title: Sincronizar o banco entre várias máquinas sem banco central
author: Felipe
date: 2026-11-12
branch: main
cost: { minutes: 1, tokens: 2492 }
---

## Decided
Nada decidido ainda: foi só análise, e a ADR 0002 (um SQLite por máquina) continua valendo. As opções levantadas: (1) cada empresa com uma máquina dona, movida pela exportação de empresas (ADR 0015); (2) uma série por máquina + pacotes de alterações cifrados, transportados por pasta compartilhada ou pelo servidor de backup (`servidor/`, ADR 0017), com notas só acrescentadas e "ganha a última alteração" para tomadores e empresas; (3) uma máquina servindo as outras por HTTP na rede local. Recomendação: 1 se as carteiras forem separadas, 2 se várias pessoas emitem para a mesma empresa.

## Tried and ruled out
O banco numa pasta compartilhada (rede do Windows, OneDrive, Dropbox): as travas do SQLite não funcionam bem em rede e esses serviços sincronizam o arquivo inteiro, o que corrompe o banco. Com SQLCipher + `.cofre`, o banco corrompido não se recupera.

## Watch out
O risco real é a numeração: a mesma empresa e a mesma série em duas máquinas dá E0014. Uma série por máquina (o Anexo I permite várias, 00001–49999) elimina o conflito. Na opção 2 ficam em aberto: a nota em `enviando`, que só a máquina dona deve consultar; o cancelamento feito por outra máquina; a chave de cifragem dividida entre as máquinas; e a privacidade (algumas empresas não podem aparecer em outras máquinas). Qualquer caminho precisa de ADR nova e /spec.
