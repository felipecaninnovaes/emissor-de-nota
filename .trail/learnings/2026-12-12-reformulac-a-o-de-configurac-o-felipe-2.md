---
title: "Reformulação de Configurações: pendências saem da tela, seções com submenu e restauração em diálogo (spec 0011)"
author: Felipe
date: 2026-12-12
branch: docs/spec-0011-reformulacao-das-configuracoes
cost: { minutes: 1, tokens: 1968 }
id: l-9558996d
scope: repo
status: active
replaces: l-9808b113
src: agent
touches:
  - docs/specs/0011-reformulacao-das-configuracoes/spec.md
  - crates/app/ui/js/configuracoes.js
  - crates/app/ui/js/trava.js
  - crates/app/src/comandos/notas.rs
---

## Decided
- "Envios sem resposta da Sefin" vira aviso no topo (todas as empresas), recalculado ao abrir/destravar e depois de cada emissão, lote, planilha, recorrente, Verificar e Encerrar; "Ver" abre diálogo com a lista.
- Cartão "Certificados vencendo (60 dias)" é removido: o carimbo de 30 dias em Empresas e o aviso na abertura já cobrem.
- Submenu lateral (Geral, E-mail, Backup, Certificados, Avançado, Sobre), uma seção por vez, com selo de situação.
- Restaurar/testar backup (arquivo ou nuvem) num diálogo em etapas com a senha mestra uma vez só.
- Atalhos num diálogo aberto por F1 e por botão em Sobre.
- Alteração não salva: pergunta antes de trocar seção, tela ou empresa; a tela não recarrega por cima.
- Verificação por roteiro manual com `just run` (não há teste de JS no projeto).

## Tried and ruled out
- Pendências só na tela Notas: Notas mostra uma empresa e um mês por vez; a lista atual junta todas as empresas e se perderia.
- Pendências numa seção de Configurações: continuaria escondida, que é o problema.
- Abas no topo ou blocos recolhíveis num rolo: o usuário preferiu o submenu lateral.
- Aviso de pendências só na abertura: uma emissão incerta durante o dia não apareceria.
- Criar testes com `node --test`: amplia o escopo (dependência e receita nova).

## Watch out
- `validarCampos` ignora campo sem caixa na tela: a aba de modelo de e-mail escondida e seções escondidas não seriam validadas.
- Não existe comando para testar backup da nuvem sem restaurar; ficou fora de escopo.

In the code: docs/specs/0011-reformulacao-das-configuracoes/spec.md; crates/app/ui/js/configuracoes.js; crates/app/ui/js/trava.js (avisos da abertura em #alertas); comando `pendentes` em crates/app/src/comandos/notas.rs.
