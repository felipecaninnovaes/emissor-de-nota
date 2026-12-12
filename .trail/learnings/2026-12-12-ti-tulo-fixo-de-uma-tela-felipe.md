---
title: "Título fixo de uma tela: o espaço do topo vai para a margem dos avisos, não para o título"
author: Felipe
date: 2026-12-12
branch: feat/reformulacao-das-configuracoes
cost: { minutes: 55, tokens: 736777 }
id: l-eb02de52
scope: repo
status: active
src: agent
touches:
  - crates/app/ui/estilo.css
  - docs/specs/0011-reformulacao-das-configuracoes/spec.md
  - docs/specs/0011-reformulacao-das-configuracoes/tasks.md
  - docs/specs/README.md
  - CHANGELOG.md
  - crates/app/ui/index.html
  - crates/app/ui/js/config_backup.js
  - docs/configuracao.md
  - docs/usuario.md
  - crates/app/ui/js/config_email.js
---

## Decided
O título de Configurações fica sticky com fundo, e o submenu gruda logo abaixo dele. Nessa tela, o padding-top da área que rola vira margem-top do bloco de avisos. Assim o título gruda no topo real (top: 0) e, parado, fica na mesma posição do título das outras telas, com ou sem avisos.

## Tried and ruled out
Seguir o padrão do cabeçalho de tabela (top negativo igual ao padding, com padding e margem negativa no título para cobrir a faixa de cima): o fundo do título cobria os últimos 20 px do aviso logo acima quando havia aviso no topo.

## Watch out
Uma variável CSS usada no scroll-padding da área que rola precisa estar definida nela, não na section filha.

In the code: crates/app/ui/estilo.css, regras `.conteudo:has(> section[data-tela="configuracoes"]:not([hidden]))` e `section[data-tela="configuracoes"] > h1`; altura do título em `--altura-titulo-config`.
