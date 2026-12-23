#!/usr/bin/env bash
set -uo pipefail

aside='^(app/src/|app/(biome\.json|index\.html|package\.json|pnpm-(lock|workspace)\.yaml|stryker\.config\.json'
aside+='|tsconfig(\.node)?\.json|vite\.config\.ts)$|hooks/|packaging/|resources/|docs/help/|[^/]+\.md$'
aside+='|package\.json$|pnpm-(lock|workspace)\.yaml$|\.markdownlint(-cli2\.jsonc|\.yaml)$|\.editorconfig$|\.github/ISSUE_TEMPLATE/'
aside+='|\.github/(FUNDING|dependabot|labeler)\.yml$|\.github/pull_request_template\.md$'
aside+='|\.github/(oversized|not-this-spanish|v2-release-pubkey)\.txt$|\.github/bridge/'
aside+='|\.github/workflows/(advisories|bundle|caches|cla|cla-recheck|commits|contributors|feed|locales'
aside+='|mutants-sweep|outside-ci|release|rules)\.yml$'
aside+='|scripts/(branches|commits|mutants-report|news|rules|signed_for|verify_manifest|verify_update)\.sh$'
aside+='|scripts/(fill_manifest|generations|mutants_broken|mutants_cover|mutants_score|oversized|workflows_parse)\.py$'
aside+='|scripts/(locales|translate)(\.test)?\.mjs$|scripts/(third-party|licence-file)(\.test)?\.mjs$|scripts/stryker-vite-glob\.mjs$|scripts/licences/|locales/)'
# English names every word the crates ask for, so a word added or dropped there can break any crate
read_by_rust='^(app/src/locales\.ts|THIRD-PARTY-(BUNDLED|LICENSES)\.md|\.github/updater-retired\.pub'
read_by_rust+='|locales/en/shell/.+)$'
words_in='^locales/[^/]+/(shell/.+|meta\.json)$'
read_by_window='^locales/'
# Rust only carries these words to the window, whose tests read every version and language in them
news='^app/src/news\.json$'
read_by_installer='^(locales/[^/]+/shell/installer\.json|\.github/workflows/(bundle|release)\.yml)$'
read_by_notices='^((app/)?(package\.json|pnpm-(lock|workspace)\.yaml)|scripts/(third-party|licence-file)\.mjs|scripts/licences/)'

# git diff quotes a path with an accent in it ("docs/help/Instalaci\303\263n.md"); the quotes would hide where it lives
changed=$(sed -E 's/^"(.*)"$/\1/')
first=$( { echo "$changed" | grep -E "$read_by_rust"; echo "$changed" | grep -vE "$aside"; } \
  | grep -v '^$' | head -1 || true)
[ -n "$first" ] && rust=true || rust=false
window=$rust
[ -n "$(grep -E '^app/' <<< "$changed" | grep -vE "$news" | head -1)" ] && window=true
words=false
[ "$rust" = "false" ] && grep -qE "$words_in" <<< "$changed" && words=true
front=$window
grep -qE "$read_by_window" <<< "$changed" && front=true
installer=$front
grep -qE "$read_by_installer" <<< "$changed" && installer=true
grep -qE "$news" <<< "$changed" && front=true
notices=$rust
grep -qE "$read_by_notices" <<< "$changed" && notices=true

echo "rust=$rust"
echo "window=$window"
echo "words=$words"
echo "front=$front"
echo "installer=$installer"
echo "notices=$notices"
echo "the first path Rust has to answer for: ${first:-none}" >&2
