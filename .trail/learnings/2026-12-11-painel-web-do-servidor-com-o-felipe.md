---
title: Painel web do servidor com o visual do app
author: Felipe
date: 2026-12-11
branch: claude/bold-rubin-1127a3
cost: { minutes: 14, tokens: 150314 }
touches:
  - servidor/estatico/estilo.css
  - servidor/src/main.rs
  - servidor/src/testes.rs
  - servidor/templates/base.html
  - servidor/templates/cliente.html
  - servidor/templates/cliente_form.html
  - servidor/templates/clientes.html
  - servidor/templates/erro.html
  - servidor/templates/excluir.html
  - servidor/templates/login.html
---

## Decided
- O painel (`servidor/templates`, `servidor/estatico/estilo.css`) copia os tokens do app (`crates/app/ui/estilo.css`: tema Papel/Carbono, mesmos nomes de variáveis) em vez de compartilhar o arquivo: o Docker do servidor só tem `servidor/` como contexto de build.
- Fontes IBM Plex copiadas para `servidor/estatico/fontes/` (só 6 pesos usados + LICENSE OFL), servidas por `include_bytes!` em `/fontes/<nome>`; CSP ganhou `font-src 'self'`. Fontes e `/icone.png` têm `Cache-Control: public, max-age=604800` (o middleware só põe `no-store` quando a rota não define).
- Menu lateral como o app (vira faixa no topo abaixo de 48rem); login no "papel pautado" da trava. Item ativo do menu vem do `titulo` ("Novo cliente" ou o resto = Clientes).
## Tried and ruled out
- `repeating-linear-gradient` com linha de 1px (como no app) perde linhas em zoom fracionário; no painel virou ladrilho `linear-gradient` + `background-size: 100% var(--pauta)`. O app tem o mesmo problema em potencial.
- Definir `{% block %}` duas vezes no base.html (um por ramo do if) não funciona no askama; abrir/fechar o wrapper com ifs separados.
## Watch out
- Ao mudar um token de cor no app, mudar também no `estilo.css` do servidor.
- Sem Docker, os testes do painel que usam Postgres (inclusive `fontes_e_icone_do_painel`) não rodam; para ver o visual, renderizar os templates com dados fictícios num teste temporário e servir a pasta.
