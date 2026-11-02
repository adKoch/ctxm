#!/usr/bin/env bash
# Checks wiki/pages against wiki/guidelines.md: front matter, the 600-word page limit,
# the 10-item folder limit, and a README.md in every folder. A page that does not open with a
# one-sentence summary is a warning, not a problem, in 0.4 (REQ-004 §2.4).
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"

readonly PAGES="$REPO_ROOT/wiki/pages"
readonly MAX_WORDS=600
readonly MAX_ITEMS=10
problems=0
warnings=0

report() {
  printf 'wiki: %s\n' "$*"
  problems=$((problems + 1))
}

warn() {
  printf 'wiki: warning: %s\n' "$*"
  warnings=$((warnings + 1))
}

check_page() {
  local page=$1 words
  head -n 1 "$page" | grep -qx -- '---' || report "${page#"$REPO_ROOT"/}: no front matter"
  grep -q '^covers:' "$page" || report "${page#"$REPO_ROOT"/}: no covers:"
  grep -q '^reviewed: [0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}$' "$page" || report "${page#"$REPO_ROOT"/}: no reviewed: date"
  words=$(wc -w <"$page")
  ((words <= MAX_WORDS)) || report "${page#"$REPO_ROOT"/}: $words words (max $MAX_WORDS)"
  opens_with_summary "$page" || warn "${page#"$REPO_ROOT"/}: no one-sentence summary under the title"
}

# True when the first paragraph under the page's `# ` title is prose (not a heading, list, table,
# quote, HTML or code block) that ends a sentence. One awk pass per page keeps the check fast.
opens_with_summary() {
  awk '
    NR == 1 && $0 == "---" { in_front_matter = 1; next }
    in_front_matter { if ($0 == "---") in_front_matter = 0; next }
    !titled { if (/^# /) { titled = 1; next } if (NF) exit; next }
    !NF { if (opened) exit; next }
    !opened && /^([#>|<*+-]|```|~~~|[0-9]+[.)] )/ { exit }
    { opened = 1; if (/[.!?]([ \t)]|$)/) { summarised = 1; exit } }
    END { exit !summarised }
  ' "$1"
}

check_folder() {
  local folder=$1 items
  [[ -f "$folder/README.md" ]] || report "${folder#"$REPO_ROOT"/}: no README.md"
  items=$(find "$folder" -mindepth 1 -maxdepth 1 | wc -l)
  ((items <= MAX_ITEMS)) || report "${folder#"$REPO_ROOT"/}: $items items (max $MAX_ITEMS)"
}

while IFS= read -r -d '' page; do check_page "$page"; done < <(find "$PAGES" -name '*.md' -print0)
while IFS= read -r -d '' folder; do check_folder "$folder"; done < <(find "$PAGES" -type d -print0)

((problems == 0)) || die "$problems wiki problem(s)"
printf 'wiki: ok (%d warning(s))\n' "$warnings"
