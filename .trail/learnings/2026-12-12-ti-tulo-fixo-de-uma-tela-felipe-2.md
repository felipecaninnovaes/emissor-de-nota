---
title: "Título fixo de uma tela: o espaço do topo vai para a margem dos avisos, não para o título"
author: Felipe
date: 2026-12-12
branch: feat/reformulacao-das-configuracoes
cost: { minutes: 2, tokens: 24590 }
id: l-27a2343a
scope: repo
status: active
replaces: l-eb02de52
src: agent
touches:
  - crates/app/ui/estilo.css
---

## Decided
O título de Configurações fica sticky com fundo, e o submenu gruda logo abaixo dele. Nessa tela, o padding-top da área que rola vira margem-top do bloco de avisos, e o título gruda em top: 0.

O recuo do título (padding-top, compensado por margem negativa) depende dos avisos:
- Sem avisos: é o espaço inteiro do topo (espaco-6). O título gruda onde já está parado e não se mexe ao rolar.
- Com avisos: é só o espaço entre aviso e título (espaco-3). O título sobe junto com os avisos e para um pouco mais alto.

## Tried and ruled out
- Seguir o padrão do cabeçalho de tabela (top negativo igual ao padding, com padding e margem negativa no título para cobrir a faixa de cima): o fundo do título cobria os últimos 20 px do aviso logo acima.
- Usar recuo fixo de espaco-3 sempre: sem avisos, o título descia e subia 20 px ao começar a rolar. O usuário viu isso como "Configuração ainda se mexendo".

## Watch out
- `:has()` não pode ficar dentro de outro `:has()`. Uma regra com `:has(> #alertas:not(:has(*)))` é descartada em silêncio. Use `:not(:has(> #alertas > *))`.
- Os avisos do topo são removidos do DOM, não escondidos; é isso que faz o seletor funcionar.
- Uma variável CSS usada no scroll-padding da área que rola precisa estar definida nela, não na section filha.

In the code: crates/app/ui/estilo.css, regras `.conteudo:has(> section[data-tela="configuracoes"]:not([hidden]))` e `section[data-tela="configuracoes"] > h1`; variáveis `--recuo-titulo-config` e `--altura-titulo-config`.
