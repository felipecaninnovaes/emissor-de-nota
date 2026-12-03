---
title: Plano da spec 0007 (locação 99.03/99.04) e o anexo VIII
author: Felipe
date: 2026-12-03
branch: docs/specs-locacao-e-procuracao
cost: { minutes: 8, tokens: 100012 }
touches:
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/spec.md
  - anexo-b-nbs2-lista-servico-nacional-snnfse-v1.01-20260122.xlsx
  - anexo_viii-tabela-correlacao-v01-02-00-20261026.xlsx
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/plan.md
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/tasks.md
---

## Decided
- O pedido e a DPS gravada levam uma cópia completa do imóvel (`IbsCbs.imovel`, com `id_cadastro` fora do XML). O cadastro `imovel` guarda unidades e ajustes em `unidades_json`. Copiar/refazer e a imutabilidade da nota autorizada vêm daí; o bloqueio de exclusão usa `json_extract(modelo_json,'$.ibs_cbs.imovel.id_cadastro')`.
- Q1: vServ e descontos = copropriedade × total com `Valor::aplicar` (meio para cima). Q3/R16: 99.03/99.04 exigem tribISSQN 4.
- A correlação cTribNac/NBS/cIndOp/cClassTrib de R8 é gerada da planilha do anexo VIII (`gerar_lista_servicos` com 2º argumento → `dados/correlacao-locacao.tsv`), não copiada do resumo da spec.

## Tried and ruled out
- Pedido só com `imovel_id` e ajustes alterados: copiar e refazer quebram quando o cadastro muda.
- Copiar à mão a tabela-resumo da spec: ela perde restrições da planilha.

## Watch out
- O anexo VIII (aba "tabela geral") é hierárquico: a célula vazia herda a de cima dentro do bloco do cTribNac. 020102 só com NBS 1.1002.20.00; 200026 só no 99.03.01; 99.03.04/05 não listam cClassTrib.
- O 200048 existe em class-trib.tsv (um subagente disse que não).
- O XSD da NT 004 tem outro `imovel` (sem cMun nem gLocacao); o PDF lê `IBSCBS/imovel/inscImobFisc`, caminho da NT 004. Na NT 009 é `IBSCBS/imovel/gUnidImob/inscImobFisc`.
- As planilhas .xlsx na raiz não estão no .gitignore: nunca adicioná-las ao commit.
