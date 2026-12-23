#!/usr/bin/env bash
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d) || exit 1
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

# a report with a baseline and one mutant, whose log says what is given
shard() {
  local at=$1 summary=$2 said=$3 log=${4:-mutants.out/log/one.log}
  mkdir -p "$at/log"
  printf 'all good\n' >"$at/log/baseline.log"
  printf '%b' "$said" >"$at/log/one.log"
  jq -n --arg summary "$summary" --arg log "$log" '{
    end_time: "2026-12-23T11:44:28Z", caught: 3, timeout: 0, missed: 1,
    outcomes: [
      {scenario: "Baseline", summary: "Success", log_path: "mutants.out/log/baseline.log"},
      {scenario: {Mutant: {name: "replace a with b", package: "cp-store"}}, summary: $summary, log_path: $log}
    ]}' >"$at/outcomes.json"
}

reads() {
  python3 "$here/mutants_broken.py" "$1" >/dev/null 2>&1
  echo $?
}

shard "$work/mutant" Unviable 'error: could not compile `cp-store` (lib) due to 1 previous error\n'
check 'a mutant that does not compile is measured' 0 "$(reads "$work/mutant")"

shard "$work/words" Unviable 'error: failed to run custom build command for `cp-core v3.0.0-dev (/tmp/crates/cp-core)`\n'
check 'a mutant the build script refuses is measured' 0 "$(reads "$work/words")"

shard "$work/caught" CaughtMutant 'test result: FAILED\n'
check 'a caught mutant is measured' 0 "$(reads "$work/caught")"

shard "$work/foreign" Unviable '\033[1merror\033[0m: could not compile `libsqlite3-sys` (lib) due to 1 previous error\n'
check 'a dependency that stops compiling is not a mutant' 1 "$(reads "$work/foreign")"

shard "$work/script" Unviable 'error: failed to run custom build command for `libsqlite3-sys v0.40.0`\n'
check 'a dependency whose build script fails is not a mutant' 1 "$(reads "$work/script")"

shard "$work/early" Unviable 'error: failed to create directory\n'
check 'a build that stops before the crate is not a mutant' 1 "$(reads "$work/early")"

shard "$work/full" Unviable 'error: could not compile `cp-store`\nNo space left on device (os error 28)\n'
check 'a full disk on macOS is not a mutant' 1 "$(reads "$work/full")"

shard "$work/windows" Unviable 'There is not enough space on the disk. (os error 112)\n' 'mutants.out\log\one.log'
check 'a full disk on Windows is not a mutant' 1 "$(reads "$work/windows")"

shard "$work/caught-full" CaughtMutant 'No space left on device (os error 28)\n'
check 'a test that fails for want of disk caught nothing' 1 "$(reads "$work/caught-full")"

shard "$work/lost" Unviable '' mutants.out/log/other.log
check 'a log that is gone proves nothing' 1 "$(reads "$work/lost")"

check 'no report at all fails' 1 "$(reads "$work/none")"

report() {
  CODE=$1 OUT=$2 GITHUB_STEP_SUMMARY=/dev/null bash "$here/mutants-report.sh" >/dev/null 2>&1
  echo $?
}
check 'a shard with survivors stays green' 0 "$(report 2 "$work/mutant")"
check 'a shard with broken builds turns red' 1 "$(report 2 "$work/foreign")"
check 'a failing baseline still turns red' 1 "$(report 4 "$work/mutant")"

score() {
  mkdir -p "$work/scored"
  FROM=$1 WANT=1 BADGE="$work/scored/mutants.json" GITHUB_STEP_SUMMARY=/dev/null \
    python3 "$here/mutants_score.py" 2>/dev/null | tail -1
}
check 'a whole sweep is scored' '75.0' "$(score "$work/mutant")"
check 'a sweep with broken builds is not' '1' "$(score "$work/foreign" | grep -c '^::error::')"

echo "$((total - failed))/$total passed"
[ "$failed" -eq 0 ]
