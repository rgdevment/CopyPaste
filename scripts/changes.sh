#!/usr/bin/env bash
set -uo pipefail

aside='^(app/src/|app/(biome\.json|index\.html|package(-lock)?\.json|stryker\.config\.json'
aside+='|tsconfig(\.node)?\.json|vite\.config\.ts)$|hooks/|packaging/|resources/|[^/]+\.md$'
aside+='|package(-lock)?\.json$|\.markdownlint(-cli2\.jsonc|\.yaml)$|\.editorconfig$|\.github/ISSUE_TEMPLATE/'
aside+='|\.github/(FUNDING|dependabot|labeler)\.yml$|\.github/pull_request_template\.md$'
aside+='|\.github/(oversized|not-this-spanish|v2-release-pubkey)\.txt$|\.github/bridge/'
aside+='|\.github/workflows/(advisories|bundle|caches|cla|cla-recheck|commits|contributors|feed|locales|mutants'
aside+='|mutants-sweep|outside-ci|release|rules)\.yml$'
aside+='|scripts/(branches|commits|mutants-report|news|rules|signed_for|verify_manifest|verify_update)\.sh$'
aside+='|scripts/(fill_manifest|generations|mutants_cover|mutants_score|oversized|workflows_parse)\.py$'
aside+='|scripts/(locales|translate)(\.test)?\.mjs$|scripts/third-party\.mjs$|scripts/licences/|locales/)'
# English names every word the crates ask for, so a word added or dropped there can break any crate
read_by_rust='^(app/src/(news\.json|locales\.ts)|THIRD-PARTY-(BUNDLED|LICENSES)\.md|\.github/updater-retired\.pub'
read_by_rust+='|locales/en/shell/.+)$'
words_in='^locales/[^/]+/(shell/.+|meta\.json)$'
read_by_window='^locales/'
read_by_installer='^(locales/[^/]+/shell/installer\.json|\.github/workflows/(bundle|release)\.yml)$'
read_by_notices='^(app/package(-lock)?\.json|package(-lock)?\.json|scripts/third-party\.mjs|scripts/licences/)'

changed=$(cat)
first=$( { echo "$changed" | grep -E "$read_by_rust"; echo "$changed" | grep -vE "$aside"; } \
  | grep -v '^$' | head -1 || true)
[ -n "$first" ] && rust=true || rust=false
window=$rust
echo "$changed" | grep -qE '^app/' && window=true
words=false
[ "$rust" = "false" ] && echo "$changed" | grep -qE "$words_in" && words=true
front=$window
echo "$changed" | grep -qE "$read_by_window" && front=true
installer=$front
echo "$changed" | grep -qE "$read_by_installer" && installer=true
notices=$rust
echo "$changed" | grep -qE "$read_by_notices" && notices=true

echo "rust=$rust"
echo "window=$window"
echo "words=$words"
echo "front=$front"
echo "installer=$installer"
echo "notices=$notices"
echo "the first path Rust has to answer for: ${first:-none}" >&2
