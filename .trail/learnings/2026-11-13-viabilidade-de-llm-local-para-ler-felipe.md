---
title: Viabilidade de LLM local para ler pedidos por e-mail
author: Felipe
date: 2026-11-13
branch: feat/0001-importacao-de-pedidos-por-email
cost: { minutes: 1, tokens: 41488 }
touches:
  - crates/nfse-emissor/src/pedido_email.rs
---

## Decided
- Nada implementado; só avaliação. A spec 0001 deixa "IA ou serviço externo para interpretar o texto" fora de escopo: mudar isso exige ADR.
- Caminho sugerido, se os padrões de crates/nfse-emissor/src/pedido_email.rs falharem com frequência: híbrido. Padrões primeiro; LLM local (llama.cpp via llama-cpp-2 ou candle, modelo 1,5B–3B Q4, saída JSON presa por gramática GBNF no formato de PedidoEmail) só como fallback quando sai NENHUM_PEDIDO ou a linha tem erro. Opcional, com o modelo baixado à parte.
- Antes de decidir: medir quantos e-mails reais (anonimizados) os padrões erram.

## Tried and ruled out
- API externa (Claude etc.): envia nome, CPF e endereço de paciente (dado de saúde, sensível pela LGPD) a terceiros; contraria o R17 da spec 0001 e o ADR 0017.
- Trocar os padrões inteiros por LLM: lento em CPU (e-mail com 100 blocos pode levar minutos; o parser atual faz em <2 s) e pode inventar dígitos.

## Watch out
- Toda saída do modelo precisa de conferência: CPF/CNPJ/valor devem aparecer literalmente no texto e passar no DV; Emissor::validar e a revisão do operador continuam.
- llama.cpp é C++ nativo: build nas 3 plataformas no CI; o release só sai se todas compilam.
