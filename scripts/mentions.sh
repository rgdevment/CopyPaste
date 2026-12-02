#!/usr/bin/env bash
set -uo pipefail

why='It keeps the repo clean and leaves everyone free to choose their own.'

named='claude|anthropic|copilot|openai|chatgpt|gpt|codex|gemini|opencode|aider|devin|windsurf|codeium|tabnine|grok|deepseek|qwen|mistral|jules|antigravity'
agents='claude|anthropic|copilot|openai|chatgpt|gpt-?[0-9][[:alnum:].-]*|gemini|codex|cursor|opencode|aider|devin|windsurf|codeium|tabnine|amazon q|grok|deepseek|qwen|mistral|jules|[[:alnum:]_.-]+\[bot\]'
vendor='((github|openai|anthropic|google|microsoft)(.s)?[[:space:]]+)?'
trailer="(co-authored|assisted|generated|created|written|authored)-by[[:space:]]*:.*($agents)"
made="(generated|created|written|authored|assisted|co-authored|made|built|drafted|powered|coded|implemented|produced)[[:space:]]+(with|by|using|via|in)[[:space:]]+(the[[:space:]]+)?\[?$vendor($agents)"
links='anthropic\.com/(product/|news/)?claude-code|(docs\.anthropic\.com|docs\.claude\.com)/[^[:space:]]*claude-code|code\.claude\.com|claude\.com/product|github\.com/anthropics/claude-code|github\.com/features/copilot|copilot\.github\.com|github\.com/openai/codex|openai\.com/(index/)?(introducing-)?codex|cursor\.(com|sh)([^[:alnum:]_-]|$)|aider\.chat|windsurf\.com|codeium\.com|devin\.ai|jules\.google'
sessions='claude\.ai/code|claude\.com/(claude-)?code|claude-session|opencode\.ai/s/|(chatgpt\.com|chat\.openai\.com)/(share|c|codex)/|claude\.ai/(share|chat|artifact|public/artifacts|project)/|gemini\.google\.com/(share|app)/|g\.co/gemini/share|grok\.com/(share|chat)/|perplexity\.ai/search/|poe\.com/s/|copilot\.microsoft\.com/shares?/|devin\.ai/sessions/|jules\.google\.com/session/|session_01[[:alnum:]]{20,}|noreply@(anthropic|openai)\.com|\+copilot@users\.noreply\.github\.com'
# only a credit counts in text: the code and its notes may name a tool it works with
credit="$trailer|$made|$links|$sessions"

kept='(^|/)(claude|agents|gemini)(\.local)?\.md$|(^|/)\.(claude|agents|codex|cursor|gemini|windsurf|opencode|copilot|continue|cline|clinerules|roo|aider[^/]*)(/|$)|(^|/)\.(cursorrules|windsurfrules|continueignore|mcp\.json)$|(^|/)\.github/(copilot-instructions\.md|instructions/|prompts/|chatmodes/|copilot/|agents/|hooks/)|(^|/)(plans|handoffs|audits)/|(^|/)([^/]*[._-])?(plan|handoff|audit)([._-][^/]*)?\.md$'

status=0

amiss() {
  if [ -n "${GITHUB_ACTIONS:-}" ]; then
    printf '::error::%s\n' "$1"
  else
    printf 'x  %s\n' "$1"
  fi
  status=1
}

hashed() {
  printf '%s' "$1" | grep -qiE '^[0-9a-f]{6,}$' && printf '%s' "$1" | grep -qE '[0-9]'
}

branch() {
  local name=$1 kind rest first word
  kind=${name%%/*}
  rest=${name#*/}
  first=${rest%%[-_./]*}
  # cursor is also a plain word, so only a tool's own branch prefix counts
  if grep -qixE "$named|cursor" <<< "$kind" || grep -qixE "$named" <<< "$first"; then
    amiss "Thanks! Please leave mentions of the tools or assistants you used out of the branch name. $why"
    printf '  %s\n' "$name"
  fi
  for word in ${name//[\/._-]/ }; do
    if hashed "$word"; then
      amiss "Thanks! Please leave the number or hash a tool added out of the branch name. $why"
      printf '  %s\n' "$name"
      return
    fi
  done
}

credited() {
  local where=$1 line found
  line=$(grep -iE -m 1 -- "$credit")
  found=$?
  case $found in
    0)
      amiss "Thanks! Please leave mentions of the tools or assistants you used out of $where. $why"
      printf '  %s\n' "$line"
      ;;
    1) ;;
    *) amiss "$where could not be looked through for mentions" ;;
  esac
}

paths() {
  local matched found path
  matched=$(grep -iE -- "$kept")
  found=$?
  case $found in
    0) ;;
    1) return ;;
    *) amiss "the paths could not be looked through"; return ;;
  esac
  while IFS= read -r path; do
    amiss "Thanks! Please leave out $path, which belongs to the tools or assistants you used. $why"
  done <<< "$matched"
}

case ${1:-} in
  --branch)
    [ $# -ge 2 ] || { echo "usage: mentions.sh --branch <name>"; exit 2; }
    branch "$2"
    ;;
  --title)
    [ $# -ge 2 ] || { echo "usage: mentions.sh --title <text>"; exit 2; }
    credited "the pull request's title" <<< "$2"
    ;;
  --body) credited "the pull request's description" ;;
  --paths) paths ;;
  "" | --*)
    echo "usage: mentions.sh --branch <name> | --title <text> | --body < text | --paths < paths | <revisions…>"
    exit 2
    ;;
  *)
    subjects=$(git log --no-merges --format='%h %s' "$@") || {
      amiss "the commits in $* could not be listed, so no subject was looked at"
      exit 1
    }
    while IFS= read -r line; do
      [ -n "$line" ] || continue
      credited "the commit subject ${line%% *}" <<< "${line#* }"
    done <<< "$subjects"
    ;;
esac

exit $status
