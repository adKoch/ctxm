# shellcheck shell=bash
# The refresh's question to the upstreams of the advisory inputs (scripts/update-advisories.sh): the newest commit of
# each, asked before Nix resolves them, and the check that the new lock pins exactly those. Nix answers from its
# cache when it cannot reach GitHub (a warning, exit 0), so without the question a refresh that reached no upstream
# would install old data as new. Sourced after common.sh, with WORK_DIR and SHOWN_WORK_DIR naming the run's folder
# (which holds read.lock, the lock the refresh is based on, and the empty folders git/ and git/home) and
# ADVISORY_INPUTS naming the inputs.

# Records `<input> <owner>/<repo> <commit>` for the newest commit of each advisory input's upstream, the form of
# print_pinned_heads, before nix asks: an upstream that moves before nix reaches it is refused afterwards.
read_upstream_heads() {
  local input repository commit
  for input in "${ADVISORY_INPUTS[@]}"; do
    repository="$(print_github_repository "$input" 2>>"$WORK_DIR/upstream.log")" \
      || die "$input is not a GitHub input on its default branch in flake.lock ($SHOWN_WORK_DIR/upstream.log);" \
        "the refresh asks only those; flake.lock is unchanged"
    commit="$(print_upstream_head "$repository" 2>>"$WORK_DIR/upstream.log")" || refuse_unanswered "$input"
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
# for one at the run's folder, which lies in the checkout; require_ceiling_nameable) and HTTPS without redirects
# only. So no configuration of the checkout, the home, the system or the caller reaches the question: no URL rewrite,
# SSH, askpass, credential helper, proxy or unchecked certificate, and no certificate store the caller names: the
# server's certificate is checked against the store git finds by itself. The refresh needs a direct connection.
ask_upstream_head() {
  (cd "$WORK_DIR/git" && env -i PATH="$PATH" HOME="$WORK_DIR/git/home" GIT_CONFIG_NOSYSTEM=1 \
    GIT_CONFIG_GLOBAL=/dev/null GIT_CEILING_DIRECTORIES="$WORK_DIR" GIT_TERMINAL_PROMPT=0 \
    git -c protocol.allow=never -c protocol.https.allow=always -c http.followRedirects=false \
    ls-remote "https://github.com/$1" HEAD </dev/null)
}

# GIT_CEILING_DIRECTORIES is a list separated by `:`, with no way to write a `:` of a path: a run's folder with one
# would be read as other folders, the ceiling would not hold, and git would read the checkout's configuration.
require_ceiling_nameable() {
  [[ "$WORK_DIR" != *:* ]] \
    || die "the checkout's path holds a ':', so git cannot be kept from reading the checkout's configuration when" \
      "the refresh asks the upstreams; flake.lock is unchanged; refresh from a checkout whose path holds none"
}

# No commit for an upstream: git's own words are in the log. A certificate git could not check is told apart from
# an upstream that was not reached, since more network does not help it.
refuse_unanswered() {
  if grep -qi 'certificate' "$WORK_DIR/upstream.log"; then
    die "the certificate of the upstream of $1 could not be checked ($SHOWN_WORK_DIR/upstream.log): git checks it" \
      "against the certificate store it finds by itself, and a store named in a variable (SSL_CERT_FILE," \
      "GIT_SSL_CAINFO) is not passed on; flake.lock is unchanged"
  fi
  die "the upstream of $1 cannot be reached ($SHOWN_WORK_DIR/upstream.log); flake.lock is unchanged;" \
    "refresh with the network"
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
