#!/usr/bin/env bash
# Checks wiki/pages against wiki/guidelines.md: front matter, the 600-word page limit,
# the 10-item folder limit, and a README.md in every folder.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"

readonly PAGES="$REPO_ROOT/wiki/pages"
readonly MAX_WORDS=600
readonly MAX_ITEMS=10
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
printf 'wiki: ok\n'
