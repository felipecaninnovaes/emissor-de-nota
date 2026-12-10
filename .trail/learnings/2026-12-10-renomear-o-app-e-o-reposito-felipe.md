---
title: "Renomear o app e o repositório (marca FCN NFS-e): o que pode e o que não pode mudar"
author: Felipe
date: 2026-12-10
branch: claude/quirky-lamport-b6fedd
cost: { minutes: 1, tokens: 14598 }
touches:
  - crates/app/tauri.conf.json
  - devbox.json
---

## Decided
- Ainda nada implementado. O usuário gostou da marca "FCN" para uma família de apps (FCN NFS-e, FCN NF-e...); levantamento feito do que trocar.
- Nome visível muda: productName/title/shortDescription em crates/app/tauri.conf.json, <title>/<h1> em ui/index.html, link do código-fonte (ui/app.js e index.html), endpoint do updater, e-mail de teste (nfse-emissor/src/email.rs), README e docs.
- Opcional: pacote `emissor-nfse` -> `fcn-nfse` (arrasta justfile, devbox.json, docs, alvo de log `emissor_nfse` em registro.rs) e `verAplic`/user-agents (VERSAO_APLICATIVO em nfse-emissor/src/lib.rs); verAplic vai na DPS, então exige teste XSD NT 004/NT 009.

## Tried and ruled out
- Mudar o `identifier` `br.emissor-nfse.app`: muda o upgradeCode do MSI e a pasta de dados (ADR 0014); o Windows instalaria ao lado e o app abriria sem banco.

## Watch out
- NUNCA mudar os rótulos `emissor-nfse:cofre:v1` / `emissor-nfse:banco:v1` em nfse-db/src/cofre.rs: entram na derivação da chave, nenhum banco existente abriria.
- Ao renomear o repositório no GitHub, os apps instalados seguem o redirecionamento do endpoint antigo do updater; não criar outro repositório com o nome antigo, senão a atualização automática quebra.
