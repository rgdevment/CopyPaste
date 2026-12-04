#!/usr/bin/env bash
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
changes=$here/changes.sh

total=0
failed=0

reaches() {
  local want=$1 paths=$2 got
  got=$(printf '%b' "$paths" | bash "$changes" 2>/dev/null | tr '\n' ' ')
  total=$((total + 1))
  if [ "$got" != "$want " ]; then
    failed=$((failed + 1))
    printf 'FAIL %s: expected «%s», got «%s»\n' "$paths" "$want" "$got"
  fi
}

reaches 'rust=false window=false words=false' 'locales/es/app/common.json'
reaches 'rust=false window=false words=true' 'locales/es/shell/panel.json'
reaches 'rust=false window=false words=true' 'locales/fr/meta.json\nlocales/fr/app/common.json\nlocales/fr/shell/tray.json'
reaches 'rust=false window=false words=true' 'locales/zh-Hant/shell/panel.json\nTRANSLATING.md'
reaches 'rust=false window=false words=false' 'locales/en/app/common.json'
reaches 'rust=true window=true words=false' 'locales/en/shell/panel.json'
reaches 'rust=true window=true words=false' 'locales/es/shell/panel.json\ncrates/cp-core/src/language.rs'
reaches 'rust=true window=true words=false' 'locales/es/app/common.json\ncrates/cp-panel/src/say.rs'
reaches 'rust=true window=true words=false' 'locales/es/shell/panel.json\nscripts/changes.sh'
reaches 'rust=false window=true words=false' 'locales/es/app/common.json\napp/src/languages.ts'
reaches 'rust=false window=false words=false' 'scripts/locales.mjs\n.github/workflows/locales.yml'
reaches 'rust=false window=false words=false' 'scripts/translate.mjs\nscripts/translate.test.mjs\npackage.json'
reaches 'rust=true window=true words=false' 'app/src/locales.ts'
reaches 'rust=true window=true words=false' 'crates/cp-core/build.rs'
reaches 'rust=false window=false words=false' 'README.md'
reaches 'rust=false window=false words=false' ''

if [ "$failed" -gt 0 ]; then
  printf '%s of %s change checks failed\n' "$failed" "$total"
  exit 1
fi
printf 'ok %s change checks passed\n' "$total"
