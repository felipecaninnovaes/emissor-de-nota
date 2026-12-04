#!/usr/bin/env bash
# PreToolUse (Write|Edit|MultiEdit): o Claude só edita arquivos do repositório numa worktree.
# Várias sessões no checkout principal mexem nos arquivos umas das outras; cada implementação
# ou correção, mesmo a que surge no meio de outra, ganha a própria worktree e branch.
# Ficam liberados os arquivos fora do repositório e os ignorados pelo git (ex.: settings.local.json).
source "$(dirname "$0")/_lib.sh"
read_input

file="$(json_get .tool_input.file_path)"
[ -z "$file" ] && exit 0
file="${file//\\//}"

# O arquivo pode ainda não existir: sobe até a primeira pasta que existe.
dir="$(dirname "$file")"
while [ ! -d "$dir" ]; do
  parent="$(dirname "$dir")"
  [ "$parent" = "$dir" ] && exit 0
  dir="$parent"
done

git_dir="$(git -C "$dir" rev-parse --path-format=absolute --git-dir 2>/dev/null)" || exit 0
common_dir="$(git -C "$dir" rev-parse --path-format=absolute --git-common-dir 2>/dev/null)" || exit 0

# Numa worktree adicional, --git-dir aponta para .git/worktrees/<nome>: liberado.
[ "$git_dir" != "$common_dir" ] && exit 0

# Checkout principal: só arquivos ignorados pelo git.
git -C "$dir" check-ignore -q --no-index -- "$file" 2>/dev/null && exit 0

block "Bloqueado: '$file' está no checkout principal. Toda alteração é feita numa worktree, para sessões paralelas não mexerem nos arquivos umas das outras. Crie uma com a ferramenta EnterWorktree (nome curto, ex.: fix-u-fffe-na-assinatura), crie a branch nela (git switch -c fix/...) e edite o arquivo correspondente dentro da worktree."
