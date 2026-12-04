#!/usr/bin/env bash
# Remove as worktrees de .claude/worktrees/ cujo trabalho já está na main.
# Chamado pelo SessionStart e por `just limpar-worktrees`.
#
# Só remove a worktree (e apaga a branch com `git branch -d`) quando, ao mesmo tempo:
#   - a branch teve commits próprios (reflog com mais de uma entrada): uma worktree recém-criada
#     também aponta para a main, e não pode ser confundida com trabalho entregue;
#   - a ponta da branch já está na main local (merge --ff-only feito);
#   - não há alteração nem arquivo novo fora do .gitignore;
#   - a branch não mudou nas últimas 24 horas, para não tirar a pasta de uma sessão ainda aberta;
#   - não é a worktree de onde o script foi chamado, nem está travada (git worktree lock).
# O resto fica como está. Uso: limpar-worktrees.sh [--simular]
set -u

simular=0
[ "${1:-}" = "--simular" ] && simular=1
idade_minima="${LIMPAR_WORKTREES_IDADE_MINIMA:-$((24 * 60 * 60))}" # segundos; a variável é para testes

common="$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)" || exit 0
principal="$(dirname "$common")"
pasta_worktrees="$principal/.claude/worktrees/"
atual="$(git rev-parse --show-toplevel 2>/dev/null)"
git -C "$principal" rev-parse -q --verify refs/heads/main >/dev/null || exit 0
agora="$(date +%s)"

removidas=()
falhas=()

avaliar() {
  local caminho="$1" branch="$2" travada="$3"
  case "$caminho/" in "$pasta_worktrees"*) ;; *) return ;; esac
  [ "$caminho" = "$atual" ] && return
  [ "$travada" = 1 ] && return
  [ -z "$branch" ] && return
  [ -d "$caminho" ] || return

  local ref="refs/heads/$branch"
  local entradas
  entradas="$(git -C "$principal" reflog show --format=%H "$ref" -- 2>/dev/null | wc -l)"
  [ "$entradas" -gt 1 ] || return
  git -C "$principal" merge-base --is-ancestor "$ref" refs/heads/main 2>/dev/null || return
  [ -z "$(git -C "$caminho" status --porcelain=v1 -uall 2>/dev/null)" ] || return

  local ultima
  ultima="$(git -C "$principal" reflog show -1 --date=unix --format=%gd "$ref" -- 2>/dev/null | sed -E 's/.*\{([0-9]+)\}.*/\1/')"
  [ -n "$ultima" ] && [ $((agora - ultima)) -ge "$idade_minima" ] || return

  if [ "$simular" = 1 ]; then
    removidas+=("$branch (simulação)")
    return
  fi
  if git -C "$principal" worktree remove "$caminho" >/dev/null 2>&1 \
    && git -C "$principal" branch -d "$branch" >/dev/null 2>&1; then
    removidas+=("$branch")
  else
    falhas+=("$branch")
  fi
}

caminho="" branch="" travada=0
while IFS= read -r linha; do
  case "$linha" in
    "worktree "*) caminho="${linha#worktree }" branch="" travada=0 ;;
    "branch refs/heads/"*) branch="${linha#branch refs/heads/}" ;;
    locked*) travada=1 ;;
    "") [ -n "$caminho" ] && avaliar "$caminho" "$branch" "$travada"; caminho="" ;;
  esac
done < <(git -C "$principal" worktree list --porcelain; echo)

git -C "$principal" worktree prune 2>/dev/null || true # só limpa registros de pastas já apagadas

[ ${#removidas[@]} -gt 0 ] && echo "Worktrees já entregues na main, removidas com a branch: ${removidas[*]}."
[ ${#falhas[@]} -gt 0 ] && echo "Worktrees já na main que não consegui remover (arquivo em uso?): ${falhas[*]}. Rode 'just limpar-worktrees' com elas fechadas."
exit 0
