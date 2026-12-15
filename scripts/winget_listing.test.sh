#!/usr/bin/env bash
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
script=$here/winget_listing.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

total=0
failed=0

check() {
  local what=$1 want=$2 got=$3
  total=$((total + 1))
  if [ "$got" != "$want" ]; then
    failed=$((failed + 1))
    printf 'FAIL %s: expected «%s», got «%s»\n' "$what" "$want" "$got"
  fi
}

komac_output() {
  local dir=$1 notes=$2
  mkdir -p "$dir"
  cat >"$dir/rgdevment.CoPanda.yaml" <<'EOF'
PackageIdentifier: rgdevment.CoPanda
PackageVersion: 3.15.0
DefaultLocale: en-US
ManifestType: version
ManifestVersion: 1.28.0
EOF
  cat >"$dir/rgdevment.CoPanda.locale.en-US.yaml" <<'EOF'
PackageIdentifier: rgdevment.CoPanda
PackageVersion: 3.15.0
PackageLocale: en-US
Publisher: old
PackageName: CoPanda
License: GPL-3.0
ShortDescription: old text
Tags:
  - a
  - b
  - c
ReleaseNotesUrl: https://example.com/v3.15.0
ManifestType: defaultLocale
ManifestVersion: 1.28.0
EOF
  if [ -n "$notes" ]; then
    NOTES=$notes yq -i '.ReleaseNotes = strenv(NOTES)' "$dir/rgdevment.CoPanda.locale.en-US.yaml"
  fi
}

listing=$work/listing
mkdir -p "$listing"
cat >"$listing/rgdevment.CoPanda.locale.en-US.yaml" <<'EOF'
# header
PackageIdentifier: rgdevment.CoPanda
PackageVersion: 0.0.0
PackageLocale: en-US
Publisher: rgdevment
License: GPL-3.0-only
ShortDescription: new text
Tags:
  - clipboard
ReleaseNotesUrl: https://example.com/wrong
ManifestType: defaultLocale
EOF
cat >"$listing/rgdevment.CoPanda.locale.es.yaml" <<'EOF'
PackageIdentifier: rgdevment.CoPanda
PackageLocale: es
Publisher: rgdevment
PackageName: CoPanda
ShortDescription: texto nuevo
ManifestType: locale
EOF

out=$work/merged
komac_output "$out" $'Prose one.\n\nCloses #1\nCloses #2\n\nProse two.\n\n## What\'s Changed\n* fix by @x in https://x\n\n**Full Changelog**: https://x'
bash "$script" "$out" "$listing"
en=$out/rgdevment.CoPanda.locale.en-US.yaml
es=$out/rgdevment.CoPanda.locale.es.yaml
check 'listing text wins' 'new text' "$(yq '.ShortDescription' "$en")"
check 'listing licence wins' 'GPL-3.0-only' "$(yq '.License' "$en")"
check 'listing tags replace the old ones' 'clipboard' "$(yq '.Tags | join(",")' "$en")"
check 'Komac keeps the version' '3.15.0' "$(yq '.PackageVersion' "$en")"
check 'Komac keeps the release notes url' 'https://example.com/v3.15.0' "$(yq '.ReleaseNotesUrl' "$en")"
check 'release notes keep only the prose' $'Prose one.\n\nProse two.' "$(yq '.ReleaseNotes' "$en")"
check 'no listing comment reaches the manifest' '0' "$(grep -c '^#' "$en")"
check 'a missing locale is added' 'texto nuevo' "$(yq '.ShortDescription' "$es")"
check 'the added locale takes the version' '3.15.0' "$(yq '.PackageVersion' "$es")"
check 'the added locale takes the manifest version' '1.28.0' "$(yq '.ManifestVersion' "$es")"

out=$work/komac-text
komac_output "$out" $'v3.15.0\nFirst line.\nSecond line.\nCloses #335\nCloses #342\nWhat\'s Changed\n- fix(panel): x by @rgdevment in #348\nFull Changelog: v3.14.1...v3.15.0'
bash "$script" "$out" "$listing"
check 'notes as Komac writes them keep only the prose' $'First line.\nSecond line.' "$(yq '.ReleaseNotes' "$out/rgdevment.CoPanda.locale.en-US.yaml")"

out=$work/other-version
komac_output "$out" $'v3.14.1 mentioned\nBody.'
bash "$script" "$out" "$listing"
check 'a line naming another version stays' $'v3.14.1 mentioned\nBody.' "$(yq '.ReleaseNotes' "$out/rgdevment.CoPanda.locale.en-US.yaml")"

out=$work/only-list
komac_output "$out" $'## What\'s Changed\n* fix by @x in https://x'
bash "$script" "$out" "$listing"
check 'notes that were only the PR list are dropped' 'false' "$(yq 'has("ReleaseNotes")' "$out/rgdevment.CoPanda.locale.en-US.yaml")"

out=$work/no-notes
komac_output "$out" ''
bash "$script" "$out" "$listing"
check 'no notes stay no notes' 'false' "$(yq 'has("ReleaseNotes")' "$out/rgdevment.CoPanda.locale.en-US.yaml")"

check 'an empty listing fails' '1' "$(bash "$script" "$out" "$work/none" >/dev/null 2>&1; echo $?)"

echo "$((total - failed))/$total passed"
[ "$failed" -eq 0 ]
