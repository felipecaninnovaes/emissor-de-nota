# Fluxo de trabalho com IA

Fluxo **spec-driven**: cada fase produz um artefato em Markdown, revisado por um humano, que alimenta a próxima. O tamanho da mudança decide quantas fases usar.

```
/spec ──► spec.md ──► /plan ──► plan.md + tasks.md ──► /implement ──► commits ──► /review ──► /ship ──► PR
  ▲ gate: spec aprovada   ▲ gate: plano aprovado        ▲ gate: just check verde     ▲ gate: humano faz merge
```

## Escolhendo o tamanho

| Mudança | Fases | Exemplo |
|---|---|---|
| Trivial | direto (com teste se mudar comportamento) | typo, rename local, bump de dependência |
| Pequena e clara | `/plan` → `/implement` → `/ship` | novo campo opcional, refactor contido |
| Feature / comportamento público / vaga | `/spec` → `/plan` → `/implement` → `/review` → `/ship` | tela nova, campo novo na DPS, mudança de leiaute |
| Bug | teste que reproduz → correção → `/ship` (`/spec` se a causa for de design) | rejeição da Sefin |

## Fases

### 1. `/spec` — o quê e por quê
Entrevista até ser possível escrever critérios de aceite testáveis. Saída: `docs/specs/NNNN-slug/spec.md` com requisitos (R#), critérios Dado/Quando/Então, fora de escopo, invariantes e questões abertas. **Gate:** usuário aprova (`Status: aprovada`).

Depois da spec, **abra uma sessão nova** (`/clear`). A entrevista enche o contexto de alternativas descartadas; a implementação rende mais começando só com a spec.

### 2. `/plan` — como
Explora o código, escolhe a abordagem e quebra em tarefas pequenas: cada uma cabe em um commit, deixa `just check` verde e tem um teste que a prova. Decisões difíceis de reverter viram ADR. **Gate:** usuário aprova.

### 3. `/implement` — execução
Numa branch `feat/NNNN-slug`, para cada tarefa: teste falhando → implementação mínima → `just test` → `just check` → marcar tarefa → usuário confere → commit Conventional. Desvio relevante do plano interrompe e pergunta. **Gate (automático):** o hook `Stop` não deixa o turno terminar com `just check` vermelho.

### 4. `/review` — olhos que não escreveram o código
Dois subagentes em paralelo, sem acesso à conversa: `spec-reviewer` (rastreabilidade R# → código → teste, bugs com cenário) e `security-reviewer`. Achados são consolidados por severidade; estilo é descartado de propósito — um revisor instruído a achar problemas sempre acha algo, e corrigir tudo gera abstrações desnecessárias.

### 5. `/ship` — PR
Verifica, organiza commits, push (com confirmação) e `gh pr create` com o template. **Gate:** CI verde + merge humano, local e com `--ff-only` (ver [Git](#git)).

## Git
- `main` sempre verde e protegida; trabalho em branches curtas (`feat/`, `fix/`, `refactor/`, `docs/`, `chore/`), vida de horas a poucos dias.
- Conventional Commits com título em português (`fix(emissor): ...`), validados pelo hook `commit-msg`. Código e comentários continuam em português ([AGENTS.md](../AGENTS.md)).
- Merge sem squash: cada etapa conferida continua sendo um commit na `main`.
- Merge **local, com `--ff-only`**, nunca pelo botão do GitHub: o "Rebase and merge" recria os commits e o GitHub não os assina, e a `main` perdeu as assinaturas assim de 11/11 a 03/12/2026. Com o CI verde e a branch em dia com a `main` (senão, rebase local, que assina de novo):

  ```bash
  git switch main
  git pull --ff-only
  git merge --ff-only feat/nome-da-branch
  git push origin main
  ```

  O GitHub marca o PR como merged quando os commits chegam à `main`. O ruleset da `main` com "Require signed commits" impede o merge pelo botão.
- Rebase na `main` antes do PR se houver conflito; force push só com `--force-with-lease` na própria branch.

### Worktrees

Várias sessões do Claude na mesma pasta editam os arquivos umas das outras, e o hook `Stop` de uma passava a cobrar o `just check` do trabalho pela metade da outra. Por isso cada alteração tem a própria worktree, sem precisar pedir:

- **Edição só em worktree:** `.claude/hooks/guard-worktree.sh` (PreToolUse de `Write|Edit|MultiEdit`) recusa editar arquivo do checkout principal e manda abrir uma worktree com `EnterWorktree`. Ficam liberados os arquivos fora do repositório e os ignorados pelo git (`.claude/settings.local.json`, por exemplo). Edições pelo shell (`sed`, redirecionamento) não passam pelo hook; a regra no [AGENTS.md](../AGENTS.md) vale para elas também.
- **Correção no meio de outra tarefa:** vai para outra worktree e outra branch, a partir da `main`, e não para a worktree da tarefa em andamento.
- **`Stop` por sessão:** `stop-check.sh` roda o `just check` na worktree da sessão (o `cwd` dela), e não no checkout principal.
- **Limpeza:** `.claude/hooks/limpar-worktrees.sh` roda no `SessionStart` e em `just limpar-worktrees` (`--simular` só lista). Remove a worktree e apaga a branch (`git branch -d`) só quando a branch teve commits, já está na `main` local, não tem alteração nem arquivo novo e não muda há 24 horas; worktree travada (`git worktree lock`) ou a da própria sessão nunca saem. O `target/` de cada worktree vai junto, e é o que mais ocupa disco.
- **App do Claude:** com "Auto-archive after PR merge or close" ligado, a sessão é arquivada quando o PR fica merged (o push da `main` com `--ff-only` basta para o GitHub marcar) e o app apaga a worktree dela. É configuração da conta, não do repositório.
- No Windows, a primeira compilação de uma worktree também compila o OpenSSL embutido, e o Perl do Git Bash (`/usr/bin/perl`) não o configura. O `stop-check.sh` aponta `OPENSSL_SRC_PERL` para o primeiro Perl do PATH fora do Git (o Strawberry); rodando `just` à mão pelo Git Bash, defina a variável do mesmo jeito.
- Cada worktree compila do zero na primeira vez; o `CARGO_TARGET_DIR` não é compartilhado porque builds paralelos esperariam um pelo outro no lock do cargo.

## Onde cada regra vive

| Tipo | Mecanismo | Exemplo |
|---|---|---|
| Tem que acontecer **sempre** | hook / deny rule / CI | não ler `.env`, check verde antes de parar, não commitar na main |
| Conhecimento sempre útil | `AGENTS.md` (regras do projeto) + `CLAUDE.md` (fluxo do Claude Code) | comandos, convenções não óbvias, armadilhas |
| Conhecimento de uma área | `.claude/rules/*.md` com `paths:` | regras de workflows do CI |
| Procedimento | `.claude/skills/*` | `/spec`, `/ship` |
| Trabalho delegado e isolado | `.claude/agents/*` | revisores, test-writer |
| Decisão e motivo | `docs/decisoes/` | `synchronous = FULL`, banco cifrado |

Se uma linha do `CLAUDE.md` é ignorada repetidamente, ou ela está perdida num arquivo longo demais, ou é uma regra sem exceção — e então deveria ser um hook.

## Manutenção do contexto
- Corrigiu a IA duas vezes pela mesma coisa? Adicione uma linha em "Armadilhas" no `CLAUDE.md`.
- A cada release, releia o `CLAUDE.md`: remova o que o código já mostra ou que deixou de ser verdade (`/doctor prompt-audit` ajuda).
- Preferências pessoais vão em `CLAUDE.local.md` (ignorado pelo git).
