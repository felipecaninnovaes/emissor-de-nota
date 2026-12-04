---
title: "T5 da 0007: valor da nota de locação e o pedido com imóvel"
author: Felipe
date: 2026-12-03
branch: feat/0007-locacao-de-imoveis
cost: { minutes: 7, tokens: 146760 }
touches:
  - crates/app/src/comandos/emissao.rs
  - crates/app/src/comandos/recorrencias.rs
  - crates/nfse-emissor/src/importacao.rs
  - crates/nfse-emissor/src/lib.rs
  - crates/nfse-emissor/src/montagem.rs
  - crates/nfse-emissor/src/testes.rs
  - docs/fiscal.md
  - docs/specs/0007-locacao-de-bens-imoveis-e-moveis/tasks.md
  - anexo-b-nbs2-lista-servico-nacional-snnfse-v1.01-20260122.xlsx
  - anexo_viii-tabela-correlacao-v01-02-00-20261026.xlsx
---

## Decided
- No 99.03, `PedidoEmissao.valor` é o `vTotOper`. `montar_dps` (função `parte_do_locador`) grava `vTotOper` = valor do pedido e calcula `vServ`, `vDescIncond` e `vDescCond` = copropriedade × totais com `Valor::aplicar` (meio para cima, Q1). Retenções, `{valor}` e `{valor_liquido}` usam essa parte, e o líquido desconta os descontos (`liquido_de`).
- Imóvel ou bens móveis num serviço sem IBS/CBS são recusados em `Emissor::validar_com`; sem o grupo, eles sumiriam da DPS sem aviso, porque `Dps::validar` não os vê.
- A recusa de `id_cadastro` de outra empresa ficou para a T6 (a tabela `imovel` ainda não existe).
- `PreviaDto` ganhou `locacao` (copropriedade, total, descontos totais); o `PedidoDto` só envia o imóvel na T8.

## Tried and ruled out
- Manter `valor_liquido(valor, federais, t)` no caminho da montagem: ele zera os descontos. Ficou só para os testes (`#[cfg(test)]`).

## Watch out
- O cenário de teste é ME/EPP do Simples: um serviço novo precisa de `total_tributos: PercentualSimples`, senão a E0712 aparece junto do erro esperado.
- A locação exige NT 009: nos testes, `definir_leiaute_dps(Producao, Nt009)`, porque o padrão em Produção é a NT 004.
- `trail check` acusa os arquivos da T2 e da T3 por causa do learning de outubro sobre o anexo B; o anexo VIII substituiu essa premissa.
