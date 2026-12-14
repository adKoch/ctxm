# shellcheck shell=bash
# The steps of scripts/release.sh (docs/release.md). They share the tag state set by read_tag and the temporary work
# folder created by prepare_workspace; every step dies with the reason, so nothing after a failed step runs.

RELEASE_NOTES="$REPO_ROOT/scripts/lib/release-notes.mjs"

# Sets TAG, VERSION (archive names), BASE_VERSION (changelog section, binary version) and PRERELEASE.
read_tag() {
  TAG=$1
  git -C "$REPO_ROOT" rev-parse --verify --quiet "refs/tags/$TAG" >/dev/null ||
    die "no tag $TAG in this repository"
  local parsed
  parsed=$(node "$RELEASE_NOTES" version "$TAG") || exit 1
  read -r VERSION BASE_VERSION PRERELEASE <<<"$parsed"
}

# Prepares the output folder and a scratch work folder under .cache/release-work/ that is removed on exit. Until
# mark_prepared runs, a failed run clears the partial outputs so no folder is left looking like a prepared release.
prepare_workspace() {
  OUTPUT=$1
  PREPARED=no
  mkdir -p "$OUTPUT" "$CACHE_DIR/release-work"
  remove_output
  WORK=$(mktemp -d "$CACHE_DIR/release-work/work.XXXXXX")
  trap finish_run EXIT
}

remove_output() {
  rm -f "$OUTPUT"/ctxm-*.tar.gz "$OUTPUT/SHA256SUMS" "$OUTPUT/notes.md"
}

finish_run() {
  local status=$?
  remove_workspace
  if [[ $status -ne 0 && "$PREPARED" == no ]]; then
    remove_output
  fi
}

remove_workspace() {
  if [[ -n "${WORK:-}" && -d "$WORK/checkout" ]]; then
    git -C "$REPO_ROOT" worktree remove --force "$WORK/checkout" || true
  fi
  if [[ -n "${WORK:-}" ]]; then
    rm -rf "$WORK"
  fi
}

# Extracts the base version's section from this checkout's CHANGELOG.md so a candidate shows what it will release.
write_notes() {
  node "$RELEASE_NOTES" notes "$REPO_ROOT/CHANGELOG.md" "$BASE_VERSION" >"$1" || exit 1
}

# Exports the tagged source into WORK/source and verifies that its flake builds BASE_VERSION.
prepare_source() {
  SOURCE="$WORK/source"
  mkdir -p "$SOURCE"
  git -C "$REPO_ROOT" archive "$TAG" | tar -x -C "$SOURCE"
  check_source_version "$SOURCE"
}

check_source_version() {
  local built
  built=$(nix eval --raw "path:$1#ctxm.version") || die "cannot read the version of $TAG"
  [[ "$built" == "$BASE_VERSION" ]] ||
    die "tag $TAG is version $BASE_VERSION, but its source builds ctxm $built (Cargo.toml)"
}

# Runs the tag's own scripts/check.sh in a detached worktree at TAG, in the tag's own dev shell and budget.
# Prefetches all locked crates (including non-Linux targets) so cargo about generate --frozen succeeds on cold runners,
# and resets TMPDIR inside nix develop so long-path tests stay under Linux's PATH_MAX.
run_checks() {
  echo "== checks at $TAG"
  git -C "$REPO_ROOT" worktree add --quiet --detach "$WORK/checkout" "$TAG"
  if ! (
    cd "$WORK/checkout" &&
      env -u CTXM_DEVSHELL -u CTXM_SHELL -u CTXM_FLAKE_HASH -u CTXM_ENTERED_SHELL -u CTXM_WITHIN_BUDGET \
        nix develop "$WORK/checkout#default" --command env TMPDIR=/tmp bash -c 'cargo fetch --locked && scripts/check.sh'
  ); then
    print_check_logs "$WORK/checkout/.cache/check"
    die "the checks failed at $TAG"
  fi
}

# Prints the tail of every non-empty check log before the worktree is removed so CI shows why checks failed.
print_check_logs() {
  local dir=$1 log logs=()
  [[ -d "$dir" ]] || return 0
  shopt -s nullglob
  logs=("$dir"/*.log)
  shopt -u nullglob
  for log in "${logs[@]}"; do
    [[ -s "$log" ]] || continue
    printf '== %s (last 40 lines)\n' "$(basename "$log")" >&2
    tail -n 40 "$log" >&2 || true
  done
}

# Builds the current host architecture's static binary archive and verifies its --version output.
build_binary_archive() {
  local out=$1 arch store_path
  arch=$(host_architecture) || exit 1
  echo "== building ctxm $VERSION for $arch-linux"
  store_path=$(nix build --no-link --print-out-paths "path:$SOURCE#ctxm" | tail -n 1) ||
    die "the $arch-linux build failed"
  check_binary_version "$store_path/bin/ctxm"
  pack_binary "$store_path" "$arch" "$out"
}

host_architecture() {
  local arch
  arch=$(uname -m)
  case "$arch" in
    x86_64 | aarch64) printf '%s\n' "$arch" ;;
    *) die "unsupported host architecture: $arch (expected x86_64 or aarch64)" ;;
  esac
}

check_binary_version() {
  local printed
  printed=$("$1" --version)
  [[ "$printed" == "ctxm $BASE_VERSION" ]] ||
    die "the built binary prints '$printed', not 'ctxm $BASE_VERSION'"
}

# Packs ctxm-<version>-<arch>-linux/{ctxm,LICENSE,THIRD-PARTY-NOTICES} deterministically.
pack_binary() {
  local store_path=$1 arch=$2 out=$3
  local name="ctxm-$VERSION-$arch-linux" commit_time
  commit_time=$(git -C "$REPO_ROOT" log -1 --format=%ct "$TAG")
  install -D -m 755 "$store_path/bin/ctxm" "$WORK/pack/$name/ctxm"
  install -D -m 644 "$store_path/share/doc/ctxm/LICENSE" "$WORK/pack/$name/LICENSE"
  install -D -m 644 "$store_path/share/doc/ctxm/THIRD-PARTY-NOTICES" "$WORK/pack/$name/THIRD-PARTY-NOTICES"
  tar --sort=name --owner=0 --group=0 --numeric-owner --mtime="@$commit_time" \
    -C "$WORK/pack" -cf - "$name" | gzip -n >"$out/$name.tar.gz"
}

# Builds the LGPL 2.1 corresponding source archive (nix/product.nix, release-source).
build_source_archive() {
  local out=$1 store_path
  echo "== building ctxm $VERSION source archive"
  store_path=$(nix build --no-link --print-out-paths "path:$SOURCE#release-source" | tail -n 1) ||
    die "the source archive build failed"
  install -m 644 "$store_path" "$out/ctxm-$VERSION-source.tar.gz"
}

# Writes SHA256SUMS over all *.tar.gz archives in the folder, sorted in the C locale.
write_checksums() {
  local dir=$1 archives=()
  shopt -s nullglob
  archives=("$dir"/*.tar.gz)
  shopt -u nullglob
  ((${#archives[@]} > 0)) || die "no release archives (*.tar.gz) found in $dir"
  (cd "$dir" && LC_ALL=C sha256sum -- *.tar.gz >SHA256SUMS)
}

mark_prepared() {
  PREPARED=yes
}

# Publishes an already-prepared folder (such as combined CI artifacts) after verifying notes.md and checksums.
publish_from() {
  local dir=$1
  [[ -d "$dir" ]] || die "release folder does not exist: $dir"
  [[ -s "$dir/notes.md" ]] || die "release notes missing or empty: $dir/notes.md"
  write_checksums "$dir"
  publish_release "$dir"
}

publish_release() {
  local dir=$1 archives=() latest
  command -v gh >/dev/null || die "gh not found: publishing needs the GitHub CLI (docs/release.md)"
  shopt -s nullglob
  archives=("$dir"/*.tar.gz)
  shopt -u nullglob
  ((${#archives[@]} > 0)) || die "no release archives (*.tar.gz) found in $dir"
  local flags=(--verify-tag --title "ctxm $VERSION" --notes-file "$dir/notes.md")
  [[ "$PRERELEASE" == no ]] || flags+=(--prerelease)
  latest=$(latest_flag) || exit 1
  flags+=("$latest")
  gh release create "$TAG" "${flags[@]}" "${archives[@]}" "$dir/SHA256SUMS"
  echo "published $TAG"
}

# GitHub marks every new release latest unless told otherwise. A failure to decide stops the run so an older tag
# or a release candidate never steals latest from the newest release.
latest_flag() {
  local tag_list latest tags=()
  tag_list=$(git -C "$REPO_ROOT" tag -l 'v*') || die "cannot list the release tags"
  if [[ -n "$tag_list" ]]; then
    mapfile -t tags <<<"$tag_list"
  fi
  latest=$(node "$RELEASE_NOTES" latest "$TAG" "${tags[@]}") ||
    die "cannot tell whether $TAG is the latest release"
  case "$latest" in
    yes) echo "--latest" ;;
    no) echo "--latest=false" ;;
    *) die "release-notes.mjs latest printed '$latest', not yes or no" ;;
  esac
}
