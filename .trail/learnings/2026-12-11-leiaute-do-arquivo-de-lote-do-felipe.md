---
title: Leiaute do arquivo de lote do Receita Saúde (Carnê-Leão)
author: Felipe
date: 2026-12-11
branch: claude/pensive-bardeen-2faf83
cost: { minutes: 4, tokens: 74332 }
---

## Decided
- Nada implementado; só levantamento para a spec. Fonte oficial: manual Receita Saúde v2.1 (RFB, out/2025), pergunta 24. O texto sai com `pdftotext -layout` (o exemplo de linha é imagem).
- Arquivo: CSV com ";", sem cabeçalho, até 1000 linhas, todos os pagamentos do mesmo ano. 16 campos: data pagamento DD/MM/AAAA; "R01.001.001"; ocupação (225 médico, 226 odontólogo, 230 fono, 231 fisio, 232 TO, 255 psicólogo); valor com vírgula, sem milhar, > 0; dedução vazio; descrição até 255; "PF"; CPF pagador; CPF beneficiário; vazio; CNPJ vazio; vazio; vazio; "S"; CPF do profissional (o do login no Carnê-Leão); registro profissional até 15 (vazio se só um ativo).
- Importação: e-CAC > Carnê-Leão > Escrituração > Importar Escrituração > Analisar Arquivo > Importar. Desfaz em lote por "Desfazer escrituração".
- Só pagamento de PF entra ("Recebido de" fixo PF): nota com tomador CNPJ (convênio) fica fora.

## Watch out
- O emissor não guarda CPF do titular, ocupação nem registro profissional da empresa, nem o CPF do paciente quando difere do tomador (indDest existe, o grupo dest não é modelado).
- NFS-e não tem data de pagamento; competência é só aproximação.
- Implementações de terceiros (GitHub) usam ASCII sem acento, CRLF e tiram ";" e quebras da descrição; o manual não fala de codificação.
