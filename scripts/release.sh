#!/usr/bin/env bash
# Prepares the release of a tag, and publishes it with --publish or --publish-from (docs/release.md): runs the
# tag's checks, builds the host architecture's static binary archive (with LICENSE and THIRD-PARTY-NOTICES) and
# optionally the LGPL source archive, writes notes.md and SHA256SUMS, and publishes via gh. Has no time budget of
# its own: Nix builds take their own time, and the tag's scripts/check.sh runs with its own budget.
# Usage:
#   scripts/release.sh <tag> [--with-source] [--skip-checks] [--out DIR]
#   scripts/release.sh <tag> --publish [--with-source] [--out DIR]
#   scripts/release.sh <tag> --publish-from <DIR>
# shellcheck source=lib/common.sh
source "$(dirname "${BASH_SOURCE[0]}")/lib/common.sh"
ensure_devshell "$@"
# shellcheck source=lib/release.sh
source "$REPO_ROOT/scripts/lib/release.sh"

usage() {
  die "usage: scripts/release.sh <tag> [--publish | --publish-from DIR | --skip-checks] [--with-source] [--out DIR]"
}

parse_args() {
  tag=""
  publish=no
  publish_dir=""
  with_source=no
  checks=yes
  out=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --publish) publish=yes ;;
      --publish-from)
        [[ $# -ge 2 ]] || usage
        publish_dir=$2
        shift
        ;;
      --with-source) with_source=yes ;;
      --skip-checks) checks=no ;;
      --out)
        [[ $# -ge 2 ]] || usage
        out=$2
        shift
        ;;
      -*) usage ;;
      *)
        [[ -z "$tag" ]] || usage
        tag=$1
        ;;
    esac
    shift
  done
}

validate_args() {
  [[ -n "$tag" ]] || usage
  [[ "$publish" == no || -z "$publish_dir" ]] || die "choose either --publish or --publish-from, not both"
  [[ "$publish" == no || "$checks" == yes ]] || die "--publish needs the checks; drop --skip-checks"
  if [[ -n "$publish_dir" && ("$checks" == no || "$with_source" == yes || -n "$out") ]]; then
    die "--publish-from publishes an existing folder; drop --skip-checks, --with-source and --out"
  fi
}

prepare_and_maybe_publish() {
  out=$(realpath -m "${out:-$CACHE_DIR/release/$tag}")
  prepare_workspace "$out"
  write_notes "$out/notes.md"
  prepare_source
  [[ "$checks" == no ]] || run_checks
  build_binary_archive "$out"
  [[ "$with_source" == no ]] || build_source_archive "$out"
  write_checksums "$out"
  mark_prepared
  echo "prepared $tag in $out: archives, SHA256SUMS and notes.md"
  [[ "$publish" == no ]] || publish_release "$out"
}

parse_args "$@"
validate_args
read_tag "$tag"
if [[ -n "$publish_dir" ]]; then
  publish_from "$(realpath -m "$publish_dir")"
else
  prepare_and_maybe_publish
fi
