#!/usr/bin/env bash
# Checks wiki/pages against wiki/guidelines.md: front matter, the 600-word page limit,
# the 10-item folder limit, a README.md in every folder, and a one-sentence summary under each
# page's title (REQ-004 §2.4; a problem, not a warning, since 0.5). Then what keeps the wiki true, each a finder
# of lib/wiki-findings.sh: no prose line over 120 characters, no `covers:` entry that matches no file, and no path
# under wiki/pages/ named in the code that is not there.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/wiki-findings.sh
source "$REPO_ROOT/scripts/lib/wiki-findings.sh"

readonly PAGES="$REPO_ROOT/wiki/pages"
readonly MAX_WORDS=600
readonly MAX_ITEMS=10
readonly MAX_LINE_CHARACTERS=120
problems=0

report() {
  printf 'wiki: %s\n' "$*"
  problems=$((problems + 1))
}

check_page() {
  local page=$1 words
  head -n 1 "$page" | grep -qx -- '---' || report "${page#"$REPO_ROOT"/}: no front matter"
  grep -q '^covers:' "$page" || report "${page#"$REPO_ROOT"/}: no covers:"
  grep -q '^reviewed: [0-9]\{4\}-[0-9]\{2\}-[0-9]\{2\}$' "$page" || report "${page#"$REPO_ROOT"/}: no reviewed: date"
  words=$(wc -w <"$page")
  ((words <= MAX_WORDS)) || report "${page#"$REPO_ROOT"/}: $words words (max $MAX_WORDS)"
  opens_with_summary "$page" || report "${page#"$REPO_ROOT"/}: no one-sentence summary under the title"
}

# True when the first paragraph under the page's `# ` title is prose (not a heading, list, table,
# quote, HTML or code block) that ends a sentence. A list marker is `-`, `*` or `+` followed by
# whitespace or the line end, so a paragraph opening with bold text (`**Term** is ...`) is prose.
# One awk pass per page keeps the check fast.
opens_with_summary() {
  awk '
    NR == 1 && $0 == "---" { in_front_matter = 1; next }
    in_front_matter { if ($0 == "---") in_front_matter = 0; next }
    !titled { if (/^# /) { titled = 1; next } if (NF) exit; next }
    !NF { if (opened) exit; next }
    !opened && /^([#>|<]|[*+-]([ \t]|$)|```|~~~|[0-9]+[.)] )/ { exit }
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

# Reports each line a finder prints as one problem. A finder that fails ends the check: the files it could not read
# would otherwise pass unread.
# Usage: report_findings <finder> [its argument]
report_findings() {
  local findings finding
  findings="$("$@")" || die "the wiki check could not read every file ($1; its message is above)"
  while IFS= read -r finding; do
    [[ -z "$finding" ]] || report "$finding"
  done <<<"$findings"
}

while IFS= read -r -d '' page; do check_page "$page"; done < <(find "$PAGES" -name '*.md' -print0)
while IFS= read -r -d '' folder; do check_folder "$folder"; done < <(find "$PAGES" -type d -print0)
report_findings list_long_lines "$MAX_LINE_CHARACTERS"
report_findings list_stale_covers
report_findings list_missing_pages

((problems == 0)) || die "$problems wiki problem(s)"
printf 'wiki: ok\n'
