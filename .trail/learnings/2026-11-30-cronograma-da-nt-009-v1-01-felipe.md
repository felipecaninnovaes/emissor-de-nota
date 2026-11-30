---
title: Cronograma da NT 009 v1.01 em dezembro de 2026
author: Felipe
date: 2026-11-30
branch: docs/spec-cancelamento-em-lote
cost: { minutes: 1, tokens: 47795 }
---

## Decided
- Pelo aviso do Portal da NFS-e de 26/11/2026 (reproduzido em contadores.cnt.br), os Releases 1 e 2 da NT 009 v1.01 entram em Produção em 07/12/2026. O Release 3 também está marcado para 07/12 e o Release 4 (Simples Nacional) para 24/12.
- O Release 2 muda a estrutura da DPS: o destinatário é reorganizado (item 2.11), o comExt é refeito (2.12) e entram os campos verCalcIBSCBS e vAjusteBCIBSCBSComExt. O Release 1 reposiciona CST e cClassTrib (2.16) e cria vAjusteBC.
- Anexo VI vigente: v1.04.01.

## Tried and ruled out
- A data de 01/12/2026 para o Release 1 (artigo da e-Auditoria) é anterior ao aviso de 26/11 e foi superada por 07/12.

## Watch out
- As fontes lidas não dizem se saiu XSD novo; é preciso baixar o pacote da v1.01 no Portal da NFS-e (gov.br/nfse) para conferir.
- Ainda não foi feita a comparação do leiaute NT 009 do nfse-xml com a v1.01.
- A partir de 01/01/2027, o valor "Desconhecido" deixa de ser aceito em campos do comExt, segundo a e-Auditoria.
