---
title: Fixação do DANFSe (T1 da 0006) e worktrees após mover o projeto
author: Felipe
date: 2026-12-02
branch: docs/spec-previa-da-nota-em-pdf
cost: { minutes: 8, tokens: 71736 }
touches:
  - crates/nfse-pdf/src/dados.rs
  - crates/nfse-pdf/tests/fixtures/nfse-exemplo.danfse.txt
  - docs/specs/0005-certificado-do-escritorio-por-procuracao/spec.md
  - docs/specs/0006-previa-da-nota-em-pdf/plan.md
  - docs/specs/0006-previa-da-nota-em-pdf/tasks.md
---

## Decided
- O teste `nfse_pdf::dados::testes::danfse_da_nfse_exemplo_nao_muda` compara o `{:#?}` do `Danfse` do fixture com `crates/nfse-pdf/tests/fixtures/nfse-exemplo.danfse.txt`. Para regravar depois de uma mudança intencional: `NFSE_PDF_REGRAVAR_FIXACAO=1 cargo test -p nfse-pdf danfse_da_nfse_exemplo`, e conferir o diff.

## Tried and ruled out
- `git worktree remove` a partir do E: nas worktrees que vieram junto na cópia: falha com "does not point back", porque elas pertencem ao .git do clone antigo.

## Watch out
- Com core.autocrlf=true, o .txt da fixação chega com CRLF no Windows; o teste normaliza \r\n antes de comparar.
- O projeto foi movido de D:/PROJECTS/emissor-de-nota para E:. As worktrees antigas são removidas pelo repositório do D: (`git -C D:/... worktree remove`), e depois um `git worktree prune` no E: limpa os registros que sobraram.
