#!/usr/bin/env bash
set -euo pipefail

out=${1:?usage: winget_listing.sh <manifest dir> [<listing dir>]}
here=$(cd "$(dirname "$0")" && pwd)
listing=${2:-$here/../packaging/winget}
id=rgdevment.CoPanda

if ! yq --version 2>/dev/null | grep -q mikefarah; then
  echo "::error::winget_listing.sh needs mikefarah's yq v4" >&2
  exit 1
fi

version_file=$out/$id.yaml
if [ ! -f "$version_file" ]; then
  echo "::error::no version manifest at $version_file" >&2
  exit 1
fi
version=$(yq '.PackageVersion' "$version_file")
manifest_version=$(yq '.ManifestVersion' "$version_file")

found=0
for src in "$listing"/$id.locale.*.yaml; do
  [ -f "$src" ] || continue
  found=$((found + 1))
  dst=$out/$(basename "$src")
  if [ ! -f "$dst" ]; then
    SRC=$src VERSION=$version MV=$manifest_version yq -n '
      load(strenv(SRC)) | ... comments = ""
      | .PackageVersion = strenv(VERSION)
      | .ManifestVersion = strenv(MV)' >"$dst"
    continue
  fi
  SRC=$src yq -i '
    . *= (load(strenv(SRC)) | ... comments = "" | del(.PackageVersion, .ReleaseNotes, .ReleaseNotesUrl, .ManifestVersion))
  ' "$dst"
done

if [ "$found" -eq 0 ]; then
  echo "::error::no listing files in $listing" >&2
  exit 1
fi

default_locale=$(yq '.DefaultLocale' "$version_file")
# The release title, GitHub's generated PR list and "Closes #N" lines read as noise in `winget show`.
VERSION_RE=${version//./\\.} yq -i '
  with(select(has("ReleaseNotes"));
    .ReleaseNotes |= (
      sub("^\s*[#*]*\s*v?" + strenv(VERSION_RE) + "[ \t*]*\n"; "")
      | sub("(?s)(^|\n)[#*\s]*What.s Changed.*$"; "")
      | sub("(?s)(^|\n)[#*\s]*Full Changelog.*$"; "")
      | sub("(?m)^[ \t]*Closes #[0-9]+[ \t]*\n?"; "")
      | sub("\n{3,}"; "\n\n")
      | sub("^\s+"; "")
      | sub("\s+$"; "")))
  | with(select(.ReleaseNotes == ""); del(.ReleaseNotes))
' "$out/$id.locale.$default_locale.yaml"
