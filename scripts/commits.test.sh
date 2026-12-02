#!/usr/bin/env bash
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
commits=$here/commits.sh
unset GITHUB_ACTIONS
for name in $(compgen -e | grep "^GIT_"); do unset "$name"; done

total=0
failed=0

title() {
  local want=$1 text=$2 out got
  out=$(bash "$commits" --title "$text" 2>&1)
  got=$?
  total=$((total + 1))
  if [ "$got" -ne "$want" ]; then
    failed=$((failed + 1))
    printf 'FAIL title %s: expected exit %s, got %s\n' "$text" "$want" "$got"
    return
  fi
  if [ "$want" -eq 1 ] && [ "${out:0:3}" != 'x  ' ]; then
    failed=$((failed + 1))
    printf 'FAIL title %s: no "x  " line in: %s\n' "$text" "$out"
  fi
}

title 0 'feat(panel)!: drop the old menu'
title 0 'feat!: drop the old menu'
title 0 'fix(panel): the menu yields to the wheel'
title 1 'feat(panel)!!: drop it'
title 1 'feat!(panel): drop it'
title 1 'wip: something'
title 1 'add the menu'

if [ "$failed" -gt 0 ]; then
  printf '%s of %s commit checks failed\n' "$failed" "$total"
  exit 1
fi
printf 'ok %s commit checks passed\n' "$total"
