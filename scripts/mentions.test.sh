#!/usr/bin/env bash
set -uo pipefail

here=$(cd "$(dirname "$0")" && pwd)
mentions=$here/mentions.sh
unset GITHUB_ACTIONS
for name in $(compgen -e | grep "^GIT_"); do unset "$name"; done

total=0
failed=0
out=''

run() {
  out=$("$@" 2>&1)
  return $?
}

check() {
  local label=$1 want=$2 got=$3
  total=$((total + 1))
  if [ "$got" -ne "$want" ]; then
    failed=$((failed + 1))
    printf 'FAIL %s: expected exit %s, got %s\n' "$label" "$want" "$got"
    return
  fi
  if [ "$want" -eq 1 ] && [ "${out:0:3}" != 'x  ' ]; then
    failed=$((failed + 1))
    printf 'FAIL %s: no "x  " line in: %s\n' "$label" "$out"
  fi
}

branch() {
  run bash "$mentions" --branch "$2"
  check "branch $2" "$1" $?
}

title() {
  run bash "$mentions" --title "$2"
  check "title $2" "$1" $?
}

body() {
  out=$(printf '%s' "$2" | bash "$mentions" --body 2>&1)
  check "body $3" "$1" $?
}

path() {
  out=$(printf '%s\n' "$2" | bash "$mentions" --paths 2>&1)
  check "path $2" "$1" $?
}

for name in ci/keep-tool-mentions-out docs/news-3-6-0 fix/hooks-gemini-extension feat/issue-49 feat/decade-defaced fix/cursor-jumps-after-paste \
  docs/news-what-3.5.0-brings rgdevment/fix-winget-manifest-1-28 docs/news-3.3.1 fix/release-3.3.0 \
  docs/news-3.3.0 docs/news-3.2.2 build/winget-3.2.1 docs/screenshots-3.0 \
  perf/panel-latency-2 style/theme-refresh-2 rgdevment/release-3.0.2 rgdevment/release-3.0.1 \
  rgdevment/stable-3.0 rgdevment/ubuntu-24.04 rgdevment/readme-3 rgdevment/symphonia-0-6 \
  feat/stage-0-core-spec feat/3.0-skeleton issue/56 feat/issue-48 \
  feat/arm-64-support feat/news-2.13.0 build/tauri-build-for-rust-1-100 feat/news-2-10-0 \
  rgdevment/feat-news-2-8-0 feat/news-2-7-0 feat/news-2-6-1 ci/pin-ubuntu-24.04 \
  docs/guide-1-52 fix/curve25519-dalek-5.1.0 chore/pin-15-tool-skills docs/release-1-51 \
  chore/zip-9-7-3 feat/hooks-windsurf-opencode feat/hooks-qwen-factory; do
  branch 0 "$name"
done
for name in feat/claude-fix-123-a1b2c3 claude/fix-login feat/data-folder-51b722 feat/thing-1234567 cursor/fix-x feat/issue-142-functionality-e8b168 feat/heuristic-almeida-9172ed; do
  branch 1 "$name"
done

title 1 'feat(x): add sync, generated with Claude Code'
title 1 'fix: made with GPT-5'
title 0 'feat(agents): read by Codex'
title 0 "fix(hooks): Gemini CLI's extension is detected like the Claude Code plugin"

body 1 $'Adds sync.\n\nCo-Authored-By: Claude <noreply@anthropic.com>\n' 'trailer on the 3rd line'
body 1 $'Adds sync.\nhttps://claude.ai/code/session_01ABCDEFGHIJKLMNOPQRSTUV\n' 'session link'
body 0 $'Agents\n\nCodex and Cursor are detected as agents.\nEach one gets its own settings page.\n' 'naming tools as features'
body 0 '' 'empty'

for p in CLAUDE.md docs/AGENTS.md sub/GEMINI.md .claude/settings.json .agents/skills/x/SKILL.md \
  .cursor/rules/a.mdc .mcp.json .github/copilot-instructions.md MIGRATION_PLAN.md \
  notes/refactor.plan.md plans/next.md audits/deps.md HANDOFF.md; do
  path 1 "$p"
done
for p in src/plan.rs crates/cp-core/src/agents.rs README.md docs/planning-notes.txt; do
  path 0 "$p"
done

out=$(printf '%s\n' README.md CLAUDE.md src/plan.rs .mcp.json docs/planning-notes.txt | bash "$mentions" --paths 2>&1)
code=$?
check 'mixed paths' 1 "$code"
total=$((total + 1))
if [ "$(grep -c 'Please leave out' <<< "$out")" -ne 2 ] || ! grep -q 'out CLAUDE.md,' <<< "$out" || ! grep -q 'out .mcp.json,' <<< "$out"; then
  failed=$((failed + 1))
  printf 'FAIL mixed paths: expected CLAUDE.md and .mcp.json once each, got: %s\n' "$out"
fi

scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
: > "$scratch/gitconfig"
export GIT_CONFIG_GLOBAL=$scratch/gitconfig GIT_CONFIG_NOSYSTEM=1
repo=$scratch/repo
git init -q "$repo"
git -C "$repo" config user.name Tester
git -C "$repo" config user.email tester@example.com
git -C "$repo" config commit.gpgsign false
git -C "$repo" commit -q --allow-empty -m 'chore: base'
base=$(git -C "$repo" rev-parse HEAD)

git -C "$repo" commit -q --allow-empty -m 'feat: add x'
out=$(cd "$repo" && bash "$mentions" "$base..HEAD" 2>&1)
check 'subjects clean' 0 $?

git -C "$repo" commit -q --allow-empty -m 'feat: add x, generated with Claude Code'
out=$(cd "$repo" && bash "$mentions" "$base..HEAD" 2>&1)
check 'subjects with a credit' 1 $?

out=$(bash "$mentions" 2>&1)
check 'no arguments' 2 $?
out=$(bash "$mentions" --branch 2>&1)
check 'branch without a name' 2 $?

if [ "$failed" -gt 0 ]; then
  printf '%s of %s mentions checks failed\n' "$failed" "$total"
  exit 1
fi
printf 'ok %s mentions checks passed\n' "$total"
