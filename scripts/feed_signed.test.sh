#!/usr/bin/env bash
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
script=$here/feed_signed.sh

if ! command -v minisign >/dev/null 2>&1; then
  echo "SKIP feed_signed: minisign is not installed"
  exit 0
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

total=0
failed=0

pair() {
  minisign -G -W -f -p "$work/$1.pub" -s "$work/$1.key" >/dev/null 2>&1
  tail -n 1 "$work/$1.pub"
}

primary=$(pair primary)
spare=$(pair spare)
other=$(pair other)

printf '{"version":"3.5.0"}' >"$work/file.json"

signs() {
  minisign -S -s "$work/$1.key" -m "$work/file.json" -x "$work/file.json.minisig2" -t "$2" >/dev/null 2>&1
}

expects() {
  local want=$1 what=$2 name=$3
  shift 3
  env "$@" bash "$script" "$work/file.json" "$work/file.json.minisig2" "$name" >/dev/null 2>&1
  local got=$?
  total=$((total + 1))
  if [ "$got" != "$want" ]; then
    failed=$((failed + 1))
    printf 'FAIL %s: expected %s, got %s\n' "$what" "$want" "$got"
  fi
}

signs primary "file:file.json copanda feed 3.5.0"
expects 0 'the primary key vouches' file.json FEED_PQ_KEY="$primary"
signs spare "file:file.json copanda feed 3.5.0"
expects 0 'a file signed by the spare passes' file.json FEED_PQ_KEY="$primary" FEED_PQ_KEY_SPARE="$spare"
signs other "file:file.json copanda feed 3.5.0"
expects 1 'another key is refused' file.json FEED_PQ_KEY="$primary" FEED_PQ_KEY_SPARE="$spare"
signs primary "file:file.json copanda feed 3.5.0"
expects 1 'another name is refused' latest.json FEED_PQ_KEY="$primary"
signs primary "file:file.json tisty feed 1.0"
expects 1 'another app is refused' file.json FEED_PQ_KEY="$primary"
signs primary "file:file.json copanda feed 3.5.0"
printf '{"version":"9.9.9"}' >"$work/file.json"
expects 1 'a changed file is refused' file.json FEED_PQ_KEY="$primary"
expects 65 'no keys is an error' file.json FEED_PQ_KEY= FEED_PQ_KEY_SPARE=
total=$((total + 1))
bash "$script" >/dev/null 2>&1
if [ $? != 64 ]; then
  failed=$((failed + 1))
  echo 'FAIL no arguments: expected 64'
fi

if [ "$failed" -gt 0 ]; then
  printf '%s of %s feed_signed checks failed\n' "$failed" "$total"
  exit 1
fi
printf 'ok %s feed_signed checks passed\n' "$total"
