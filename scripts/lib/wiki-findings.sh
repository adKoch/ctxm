# shellcheck shell=bash
# What scripts/check-wiki.sh finds by reading across the wiki and the code. Each function named `list_<findings>` is
# a finder: it reads the checkout and prints one finding per line, `<place>: <what is wrong>; <what to do>`, in a
# fixed order, and nothing when all is well. A finder counts nothing and ends nothing (check-wiki.sh reports its
# lines), and fails when it could not read its files, so nothing unread passes. Its body is a subshell at the
# repository's root, so its folder and its options stay inside. Sourced after common.sh.

# The places of the checkout that hold code. A wiki page named there, in a comment or a message, is one a reader
# will open.
readonly CODE_PLACES=(scripts crates web/src web/stub web/tests web/scripts tests nix flake.nix)
# A path under wiki/pages/ as code names it. It ends before a full stop, which ends the sentence and is no part of
# the path, or with the first character of a glob or a placeholder (`*`, `<name>`, `{a,b}`, `$variable`).
readonly NAMED_PAGE_PATTERN='wiki/pages/[A-Za-z0-9_./-]*[A-Za-z0-9_/*<{$[?-]'

# Prints each prose line of a page that is longer than the given number of characters and could be wrapped. Front
# matter, tables, headings and fenced code blocks are not prose. Characters are counted, not bytes, on any host
# locale: under LC_ALL=C a UTF-8 character is its bytes, and its continuation bytes (0x80-0xBF) are left out.
# Over 20 lines: it is one awk program, whose two functions read best beside the rules that call them.
# Usage: list_long_lines <most characters>
list_long_lines() (
  cd "$REPO_ROOT" || exit
  # shellcheck disable=SC2016 # the program is awk's, its `$0` is not the shell's
  print_pages | LC_ALL=C xargs -0 -r awk -v most="$1" '
    FNR == 1 { fence = ""; in_front_matter = ($0 == "---"); if (in_front_matter) next }
    in_front_matter { if ($0 == "---") in_front_matter = 0; next }
    match($0, /^[ \t]*(```|~~~)/) { toggle_fence(substr($0, RLENGTH - 2, 3)); next }
    fence != "" || /^[ \t]*\|/ || /^#/ { next }
    { characters = $0; gsub(/[\200-\277]/, "", characters) }
    length(characters) > most && can_wrap($0) {
      printf "%s:%d: %d characters (max %d); wrap it, and give a code span too long for any line a line of its own\n",
        FILENAME, FNR, length(characters), most
    }
    # A block opened by one fence is closed by the same one: the other fence inside it is text of the block.
    function toggle_fence(marker) { if (fence == "") fence = marker; else if (fence == marker) fence = "" }
    # A line cannot be wrapped when it is one piece: after its indent and its list or quote marker, a code span or
    # a word (a command, an address) with no space outside it. Such a line passes at any length.
    function can_wrap(text) {
      sub(/^[ \t]*((>|[-*+]|[0-9]+[.)])[ \t]+)*/, "", text)
      gsub(/`[^`]*`/, "x", text)
      sub(/[ \t]+$/, "", text)
      return text ~ /[ \t]/
    }
  '
)

# The wiki's pages, NUL-separated and sorted by bytes. Called at the repository's root.
print_pages() {
  find wiki/pages -name '*.md' -print0 | LC_ALL=C sort -z
}

# Prints each `covers:` entry of a page that names nothing in the checkout, and each `covers:` that is not a list on
# one line, whose entries cannot be read.
list_stale_covers() (
  local values page value
  cd "$REPO_ROOT" || exit
  shopt -s globstar dotglob nullglob
  values="$(print_covers_values)" || exit
  while IFS=$'\t' read -r page value; do
    [[ -z "$page" ]] || print_stale_entries "$page" "$value"
  done <<<"$values"
)

# Prints `<page><tab><the value of its covers:>` for each page whose front matter has one. Called at the repository's
# root.
print_covers_values() {
  # shellcheck disable=SC2016 # the program is awk's, its `$0` is not the shell's
  print_pages | LC_ALL=C xargs -0 -r awk '
    FNR == 1 { in_front_matter = ($0 == "---"); next }
    in_front_matter && $0 == "---" { in_front_matter = 0 }
    in_front_matter && sub(/^covers:[ \t]*/, "") { sub(/[ \t\r]+$/, ""); printf "%s\t%s\n", FILENAME, $0 }
  '
}

# Entries are parted by commas and spaces, so a path holding either is read as two entries, and named as two.
# Usage: print_stale_entries <page> <the value of its covers:>
print_stale_entries() {
  local page=$1 value=$2 entries entry
  if [[ "$value" != '['*']' ]]; then
    printf '%s: covers: is not a list on one line, so its paths are not checked; write it as covers: [a, b]\n' "$page"
    return
  fi
  IFS=$', \t' read -r -a entries <<<"${value:1:-1}"
  for entry in "${entries[@]}"; do
    [[ -z "$entry" ]] || names_a_path "$entry" ||
      printf '%s: covers: %s matches no file; name the path the page describes now, or take it out\n' "$page" "$entry"
  done
}

# True when the path or glob names something in the checkout; `**` crosses folders. A glob that ends in `/**` asks
# only whether its folder holds anything, so a large folder (web/node_modules/ once it is installed) is not walked. A
# path that leaves the checkout (`..`) names nothing in it. Called at the repository's root, with globstar, dotglob
# and nullglob set.
names_a_path() {
  local glob=$1 match IFS=
  [[ "/$glob/" != *'/../'* ]] || return 1
  [[ "$glob" != *'/**' ]] || glob="${glob%'**'}*"
  # shellcheck disable=SC2231 # the entry is expanded as a glob, in one piece (IFS is empty)
  for match in ./$glob; do
    [[ ! -e "$match" && ! -L "$match" ]] || return 0
  done
  return 1
}

# Prints each place in the code that names a path under wiki/pages/ that is not there: a page that was moved, split
# or removed. The whole file is read, not its comments alone: telling a comment from other text needs each
# language's grammar. Text that only looks like such a path (a test's seed) is built from parts.
list_missing_pages() (
  local matches match
  cd "$REPO_ROOT" || exit
  matches="$(find_named_pages)" || exit
  while IFS= read -r match; do
    [[ -z "$match" ]] || is_page_there "${match##*:}" ||
      printf '%q: names %s, which is not there; name the page that holds it now\n' "${match%:*}" "${match##*:}"
  done <<<"$matches" | LC_ALL=C sort
)

# Prints `<file>:<line>:<path>` for each path under wiki/pages/ named in the code. No match is no output; a grep
# error (status 2: a place that is missing or cannot be read) fails it. Called at the repository's root.
find_named_pages() {
  local status=0
  LC_ALL=C grep -rnoIE -e "$NAMED_PAGE_PATTERN" -- "${CODE_PLACES[@]}" || status=$?
  ((status < 2))
}

# A path that ends with the first character of a glob or a placeholder is judged by the folder before it. A path
# that leaves the wiki (`..`) is not there. Called at the repository's root.
# Usage: is_page_there <path, as NAMED_PAGE_PATTERN matched it>
is_page_there() {
  local path=$1
  [[ "$path" != *[*\<\{\$[?] ]] || path="${path%/*}"
  [[ "/$path/" != *'/../'* && -e "$path" ]]
}
