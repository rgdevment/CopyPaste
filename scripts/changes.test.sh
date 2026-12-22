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

reaches 'rust=false window=false words=false front=true installer=true notices=false' 'locales/es/app/common.json'
reaches 'rust=false window=false words=true front=true installer=true notices=false' 'locales/es/shell/panel.json'
reaches 'rust=false window=false words=true front=true installer=true notices=false' 'locales/fr/meta.json\nlocales/fr/app/common.json\nlocales/fr/shell/tray.json'
reaches 'rust=false window=false words=true front=true installer=true notices=false' 'locales/zh-Hant/shell/panel.json\nTRANSLATING.md'
reaches 'rust=false window=false words=false front=true installer=true notices=false' 'locales/en/app/common.json'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'locales/en/shell/panel.json'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'locales/es/shell/panel.json\ncrates/cp-core/src/language.rs'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'locales/es/app/common.json\ncrates/cp-panel/src/say.rs'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'locales/es/shell/panel.json\nscripts/changes.sh'
reaches 'rust=false window=true words=false front=true installer=true notices=false' 'locales/es/app/common.json\napp/src/languages.ts'
reaches 'rust=false window=false words=false front=false installer=false notices=false' 'scripts/locales.mjs\n.github/workflows/locales.yml'
reaches 'rust=false window=false words=false front=false installer=false notices=true' 'scripts/translate.mjs\nscripts/translate.test.mjs\npackage.json'
reaches 'rust=false window=false words=false front=false installer=false notices=false' 'scripts/stryker-vite-glob.mjs'
reaches 'rust=false window=false words=false front=false installer=false notices=true' 'scripts/licence-file.mjs'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'app/src/locales.ts'
reaches 'rust=false window=false words=false front=true installer=false notices=false' 'app/src/news.json'
reaches 'rust=false window=false words=false front=true installer=false notices=false' 'app/src/news.json\ndocs/help/Settings.md'
reaches 'rust=false window=true words=false front=true installer=true notices=false' 'app/src/news.json\napp/src/App.tsx'
reaches 'rust=false window=false words=false front=true installer=true notices=false' 'app/src/news.json\nlocales/es/app/common.json'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'app/src/news.json\napp/src-tauri/src/welcome.rs'
reaches 'rust=false window=true words=false front=true installer=true notices=false' 'app/src/news.json.bak'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'newdir/app/src/news.json'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'crates/cp-core/build.rs'
reaches 'rust=false window=false words=false front=false installer=false notices=false' 'README.md'
reaches 'rust=false window=false words=false front=false installer=false notices=false' ''
reaches 'rust=false window=false words=false front=false installer=false notices=false' 'README.md'
reaches 'rust=false window=false words=false front=false installer=false notices=false' 'docs/help/Home.md\ndocs/help/_Sidebar.md'
reaches 'rust=false window=false words=false front=false installer=false notices=false' '"docs/help/Instalaci\\\\303\\\\263n.md"'
reaches 'rust=true window=true words=false front=true installer=true notices=true' '"newdir/caf\\\\303\\\\251.txt"'
reaches 'rust=true window=true words=false front=true installer=true notices=true' 'newdir/thing.txt'
reaches 'rust=false window=false words=false front=true installer=true notices=false' 'locales/es/app/common.json'
reaches 'rust=false window=false words=true front=true installer=true notices=false' 'locales/es/shell/installer.json'
reaches 'rust=false window=false words=false front=false installer=true notices=false' '.github/workflows/release.yml'
reaches 'rust=false window=true words=false front=true installer=true notices=true' 'app/package-lock.json'
reaches 'rust=false window=false words=false front=false installer=false notices=true' 'scripts/third-party.mjs'
reaches 'rust=false window=false words=false front=false installer=false notices=true' 'scripts/licences/MIT.txt'
reaches 'rust=true window=true words=false front=true installer=true notices=true' '.github/workflows/ci.yml'
reaches 'rust=false window=true words=false front=true installer=true notices=false' 'app/src/App.tsx'

big=locales/es/app/common.json
for i in $(seq 1 20000); do
  big+=$'\n'"NOTE_a_rather_long_markdown_file_name_number_$i.md"
done
reaches 'rust=false window=false words=false front=true installer=true notices=false' "$big"

if [ "$failed" -gt 0 ]; then
  printf '%s of %s change checks failed\n' "$failed" "$total"
  exit 1
fi
printf 'ok %s change checks passed\n' "$total"
