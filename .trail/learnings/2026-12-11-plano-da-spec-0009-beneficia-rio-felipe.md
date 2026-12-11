---
title: "Plano da spec 0009: beneficiário no dest e exportação Receita Saúde"
author: Felipe
date: 2026-12-11
branch: claude/angry-lumiere-29be7c
cost: { minutes: 11, tokens: 236345 }
touches:
  - docs/specs/0009-exportacao-receita-saude/plan.md
---

## Decided
- Plano da spec 0009 (Receita Saúde) aprovado: `Dps::destinatario: Option<Destinatario { cpf, nome }>`; `indDest` derivado dele; sai `IbsCbs::destinatario_diferente_do_tomador` (sem tela, sempre false; JSON antigo continua legível, nenhum tipo usa deny_unknown_fields).
- `dest` (CPF, xNome) logo depois de `indDest`: NT 009 em infDPS (entre toma e serv), NT 004 dentro de IBSCBS. TCRTCInfoDest igual nos XSD 20260727 e 20261124.
- Data do pagamento e marca de exportação ficam fora do XML: colunas `dps.pago_em` e `dps.receita_saude_exportada_em` via ajustes.rs. Data efetiva = COALESCE(pago_em, data local do dhEmi em modelo_json). Campos da empresa e o beneficiário da recorrência vão na migração 0012.
- Exportação: botão "Receita Saúde" em Notas emitidas (escolha do usuário); regras puras em nfse-core/receita_saude.rs, motor em nfse-emissor/receita_saude.rs; marca só depois de todos os arquivos gravados.
- Backup é VACUUM INTO: colunas novas vão junto sem código.

## Tried and ruled out
- Gravar plan.md na worktree de outra sessão (bold-rubin): o hook PreToolUse recusa escrever fora da worktree da própria sessão.

## Watch out
- DANFSe (nfse-pdf/src/dados.rs) só lê `dest` dentro de IBSCBS; na NT 009 ele fica em infDPS e precisa ser lido lá também.
- Erros de validação da prévia são uma lista de textos; para marcar o campo, usar o prefixo `campo: motivo`, como o erroNoCampo de imoveis.js.
