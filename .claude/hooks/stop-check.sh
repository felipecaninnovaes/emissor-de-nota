#!/usr/bin/env bash
# Stop: impede o Claude de encerrar o turno com `just check` quebrado.
# Só roda se há mudanças fora de docs (*.md) e se o estado mudou desde o último check verde.
source "$(dirname "$0")/_lib.sh"
read_input

# Pasta da sessão (a worktree dela), não CLAUDE_PROJECT_DIR: com várias sessões, o checkout
# principal tem o trabalho pela metade das outras.
cwd="$(json_get .cwd)"
cd "${cwd:-$(project_dir)}" 2>/dev/null || exit 0
dir="$(git rev-parse --show-toplevel 2>/dev/null)" || exit 0
cd "$dir" || exit 0

# No checkout principal o Claude não edita (guard-worktree.sh): o que houver lá é de outra sessão
# ou do usuário.
[ "$(git rev-parse --path-format=absolute --git-dir)" = "$(git rev-parse --path-format=absolute --git-common-dir)" ] && exit 0

changed="$(git status --porcelain=v1 -uall | sed -E 's/^.{3}//; s/.* -> //' | grep -Ev '\.md$' || true)"
[ -z "$changed" ] && exit 0

# Fingerprint do working tree: evita rodar o check de novo se nada mudou desde o último sucesso.
state="$({ git status --porcelain=v1 -uall; git diff; git diff --cached; \
  git ls-files -o --exclude-standard -z | xargs -0 -r git hash-object --; } | git hash-object --stdin)"
stamp="$dir/.claude/.stop-check.ok"
[ -f "$stamp" ] && [ "$(cat "$stamp")" = "$state" ] && exit 0

if ! command -v just >/dev/null 2>&1; then
  echo "stop-check: 'just' não encontrado — verificação NÃO executada. Entre no devbox shell ou instale o just." >&2
  exit 1
fi

# No Windows o hook roda no Git Bash, cujo /usr/bin/perl vem antes do Strawberry Perl e não compila
# o OpenSSL embutido (falta módulo). Numa worktree nova o target/ começa vazio e o OpenSSL é compilado:
# aponta o openssl-src para o primeiro Perl do PATH que não seja o do Git.
if [ -z "${OPENSSL_SRC_PERL:-}" ] && command -v cygpath >/dev/null 2>&1; then
  for p in $(type -ap perl); do
    case "$p" in /usr/bin/* | /bin/*) ;; *) OPENSSL_SRC_PERL="$(cygpath -w "$p")"; export OPENSSL_SRC_PERL; break ;; esac
  done
fi

if out="$(just check 2>&1)"; then
  printf '%s' "$state" > "$stamp"
  exit 0
fi

{
  echo "'just check' falhou. Corrija antes de encerrar (últimas linhas):"
  printf '%s\n' "$out" | tail -n 60
} >&2
exit 2
