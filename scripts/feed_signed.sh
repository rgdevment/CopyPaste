#!/usr/bin/env bash
set -euo pipefail

file=${1:-}
sig=${2:-}
name=${3:-}

if [ -z "$file" ] || [ -z "$sig" ] || [ -z "$name" ]; then
  echo "usage: feed_signed.sh <file> <file.minisig2> <name it is served as>" >&2
  exit 64
fi

keys=()
if [ -n "${FEED_PQ_KEY:-}" ]; then keys+=("$FEED_PQ_KEY"); fi
if [ -n "${FEED_PQ_KEY_SPARE:-}" ]; then keys+=("$FEED_PQ_KEY_SPARE"); fi
if [ "${#keys[@]}" -eq 0 ]; then
  echo "::error::feed_signed: neither FEED_PQ_KEY nor FEED_PQ_KEY_SPARE is set"
  exit 65
fi

for key in "${keys[@]}"; do
  if said=$("${MINISIGN2:-minisign}" -V -Q -P "$key" -m "$file" -x "$sig" 2>/dev/null); then
    words=" $(printf '%s' "$said" | tr -s '[:space:]' ' ') "
    case "$words" in
      *" file:$name "*) ;;
      *) echo "::error::$name verifies, and is signed as another file: $said"; exit 1 ;;
    esac
    case "$words" in
      *" copanda "*) ;;
      *) echo "::error::$name verifies, and is signed for another app: $said"; exit 1 ;;
    esac
    echo "$name verifies and is signed as itself"
    exit 0
  fi
done

echo "::error::$name does not verify against the feed's keys, so no copy would believe it"
exit 1
