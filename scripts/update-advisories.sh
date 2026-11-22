#!/usr/bin/env bash
# Refreshes the advisory data the dependency audit reads (docs/scripts.md, The dependency audit): moves the two
# advisory inputs of flake.lock, and no other input, to their newest commits. It is the only script that fetches
# advisory data, and the fetch counts in its time budget. It prints the day and the number of records of both sources
# before and after: no lower bound is set for them, so a sharp drop is the only sign of data that finds less.
# All or nothing, and bound to the flake.lock it read: the new lock is written to a folder of this run under
# .cache/update-advisories/ from a copy of flake.lock taken at the start, the audit shell is built from it, and only
# then does it replace flake.lock in one rename, refusing when flake.lock changed since the copy. Nix answers from its
# cache when it cannot reach GitHub, so the newest commits are asked of the upstream first and a new lock that does not
# pin them is refused: a refresh that did not reach the upstream reports no data and installs nothing. Afterwards run
# scripts/audit.sh and commit flake.lock by itself (nix rule 3).
# It runs in the default shell: it must work when the data pinned now can no longer be fetched or built.
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
ensure_budget "$@"
# shellcheck source=lib/advisories.sh
source "$REPO_ROOT/scripts/lib/advisories.sh"

readonly REFRESHES_DIR="$CACHE_DIR/update-advisories"
readonly LOCK="$REPO_ROOT/flake.lock"
readonly ADVISORY_INPUTS=(advisories-rustsec advisories-github)
WORK_DIR=""
SHOWN_WORK_DIR=""
FINISHED=""
KEEP_WORK_DIR=""

main() {
  prepare_work_dir
  trap clean_up EXIT
  describe_pinned_data
  read_upstream_heads
  write_new_lock
  require_upstream_heads
  if new_lock_moves_nothing; then
    printf 'the advisory data is already the newest; flake.lock is unchanged\n'
  else
    install_new_data
  fi
  FINISHED=1
}

new_lock_moves_nothing() {
  cmp -s "$WORK_DIR/new.lock" "$WORK_DIR/read.lock"
}

install_new_data() {
  describe_new_data
  replace_lock
  printf 'flake.lock pins the new data; run scripts/audit.sh, then commit flake.lock by itself\n'
}

# A folder of this run, so two refreshes never share one (nix rule 8), with the copy of flake.lock everything after
# is based on.
prepare_work_dir() {
  mkdir -p "$REFRESHES_DIR"
  remove_stale_runs "$REFRESHES_DIR"
  WORK_DIR="$(mktemp -d "$REFRESHES_DIR/run.XXXXXX")"
  SHOWN_WORK_DIR="${WORK_DIR#"$REPO_ROOT"/}"
  cp "$LOCK" "$WORK_DIR/read.lock"
}

# The data pinned now is counted only when it is in the store: it is not fetched again for a count.
describe_pinned_data() {
  if ! print_flake_advisories --offline --reference-lock-file "$WORK_DIR/read.lock" \
    >"$WORK_DIR/before" 2>"$WORK_DIR/before.log"; then
    note_before_not_counted "the data pinned now is not in the store, so it is not counted"
  elif ! print_counts before; then
    note_before_not_counted "the data pinned now cannot be counted"
  fi
}

# The line names its log, so the run's folder is kept for it (remove_stale_runs removes it later).
note_before_not_counted() {
  KEEP_WORK_DIR=1
  printf 'before: %s (%s/before.log)\n' "$1" "$SHOWN_WORK_DIR"
}

# Records `<input> <owner>/<repo> <commit>` for the newest commit of each advisory input's upstream, the form of
# print_pinned_heads, before nix asks: an upstream that moves before nix reaches it is refused afterwards.
read_upstream_heads() {
  local input repository commit
  for input in "${ADVISORY_INPUTS[@]}"; do
    repository="$(print_github_repository "$input")" \
      || die "$input is not a GitHub input on its default branch in flake.lock; the refresh asks only those"
    commit="$(print_upstream_head "$repository" 2>>"$WORK_DIR/upstream.log")" \
      || die "the upstream of $input cannot be reached ($SHOWN_WORK_DIR/upstream.log); flake.lock is unchanged;" \
        "refresh with the network"
    printf '%s %s %s\n' "$input" "$repository" "$commit" >>"$WORK_DIR/upstream"
  done
}

# Prints `<owner>/<repo>` of the input in the lock read, when it follows a GitHub repository's default branch.
print_github_repository() {
  jq -er --arg input "$1" '.nodes[.nodes.root.inputs[$input]].original
    | select(.type == "github" and .ref == null and .rev == null) | "\(.owner)/\(.repo)"' "$WORK_DIR/read.lock"
}

# Prints the commit at the head of the repository's default branch on GitHub.
print_upstream_head() {
  local commit
  commit="$(ask_upstream_head "$1" | cut -f1)"
  [[ "$commit" =~ ^[0-9a-f]{40}$ ]] || { printf 'no commit for HEAD of %s\n' "$1" >&2; return 1; }
  printf '%s\n' "$commit"
}

# git gets an empty environment and home, a folder of its own that is in no repository (the ceiling stops the search
# for one at the run's folder, which lies in the checkout) and HTTPS without redirects only. So no configuration of
# the checkout, the home or the caller reaches the question: no URL rewrite, SSH, askpass, credential helper, proxy or
# unchecked certificate.
ask_upstream_head() {
  mkdir -p "$WORK_DIR/git/home"
  (cd "$WORK_DIR/git" && env -i PATH="$PATH" HOME="$WORK_DIR/git/home" GIT_CONFIG_NOSYSTEM=1 \
    GIT_CONFIG_GLOBAL=/dev/null GIT_CEILING_DIRECTORIES="$WORK_DIR" GIT_TERMINAL_PROMPT=0 \
    git -c protocol.allow=never -c protocol.https.allow=always -c http.followRedirects=false \
    ls-remote "https://github.com/$1" HEAD </dev/null)
}

# Writes the lock with only the advisory inputs moved; nix writes nothing when they are already the newest. A TTL of 0
# makes nix ask GitHub for the newest commits instead of reusing its answer of the last hour.
write_new_lock() {
  cp "$WORK_DIR/read.lock" "$WORK_DIR/new.lock"
  nix flake update "${ADVISORY_INPUTS[@]}" --flake "$REPO_ROOT" --option tarball-ttl 0 \
    --reference-lock-file "$WORK_DIR/read.lock" --output-lock-file "$WORK_DIR/new.lock"
}

# Nix's cached answer (its warning "unable to download ... using cached version", and exit 0) or an upstream that moved
# since read_upstream_heads gives a lock without the newest commits: it is neither installed nor called the newest.
require_upstream_heads() {
  if ! print_pinned_heads "$WORK_DIR/new.lock" >"$WORK_DIR/pinned" 2>>"$WORK_DIR/upstream.log" \
    || ! cmp -s "$WORK_DIR/upstream" "$WORK_DIR/pinned"; then
    die "the new lock does not pin the upstream's newest commits ($SHOWN_WORK_DIR/upstream, pinned): Nix answered" \
      "from its cache (no network, GitHub's rate limit) or an upstream moved; flake.lock is unchanged;" \
      "run $(shown_script_path) again later"
  fi
}

# Prints `<input> <owner>/<repo> <commit>` for each advisory input the lock pins.
print_pinned_heads() {
  local input
  for input in "${ADVISORY_INPUTS[@]}"; do
    jq -er --arg input "$input" '.nodes[.nodes.root.inputs[$input]]
      | "\($input) \(.original.owner)/\(.original.repo) \(.locked.rev)"' "$1"
  done
}

# Without the counts nothing would show data that finds less, so a refresh that cannot count installs nothing.
describe_new_data() {
  print_flake_advisories --reference-lock-file "$WORK_DIR/new.lock" >"$WORK_DIR/after" 2>"$WORK_DIR/after.log" \
    || die "the audit shell cannot be built from the new data ($SHOWN_WORK_DIR/after.log); flake.lock is unchanged"
  print_counts after \
    || die "the new data cannot be counted ($SHOWN_WORK_DIR/after.log); flake.lock is unchanged; report the log"
}

# Prints the day and the number of records of both sources from the values print_flake_advisories wrote, or fails
# with the reason in <label>.log.
print_counts() {
  local label=$1 values crates npm
  mapfile -t values <"$WORK_DIR/$label"
  crates="$(count_rustsec_advisories "${values[0]}" 2>>"$WORK_DIR/$label.log")" || return 1
  npm="$(node "$REPO_ROOT/scripts/audit/zip-records.mjs" "${values[2]}/osv-scanner/npm/all.zip" \
    2>>"$WORK_DIR/$label.log")" || return 1
  printf '%-7s crates %s, %s advisories (RustSec); npm %s, %s records (GitHub)\n' \
    "$label:" "${values[1]}" "$crates" "${values[3]}" "$npm"
}

# The advisories cargo-audit loads: one Markdown file each, for crates and for Rust itself.
count_rustsec_advisories() {
  find "$1/crates" "$1/rust" -type f -name '*.md' | wc -l
}

# Renames the new lock from the run's folder over flake.lock in one step, so an interrupted refresh leaves the old one
# whole and stages nothing outside the ignored .cache/. A rename is one step only within one file system, so another
# one under .cache/ is refused. A flake.lock that changed since it was read (a checkout, a merge) is left as it is.
replace_lock() {
  [[ "$(stat -c %d "$WORK_DIR")" == "$(stat -c %d "$REPO_ROOT")" ]] \
    || die "$SHOWN_WORK_DIR is on another file system than flake.lock, so the lock cannot be replaced in one step;" \
      "flake.lock is unchanged; keep .cache/ inside the checkout's file system"
  chmod --reference="$LOCK" "$WORK_DIR/new.lock"
  cmp -s "$WORK_DIR/read.lock" "$LOCK" \
    || die "flake.lock changed while the refresh ran; it is left as it is now; run $(shown_script_path) again"
  mv -f "$WORK_DIR/new.lock" "$LOCK"
}

# The run's folder stays when the refresh failed or a line named a log there, for that log.
clean_up() {
  if [[ -n "$FINISHED" && -z "$KEEP_WORK_DIR" ]]; then
    rm -rf "$WORK_DIR"
  fi
}

main "$@"
