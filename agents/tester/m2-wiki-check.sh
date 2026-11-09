#!/usr/bin/env bash
# TSK-111 manual probe: check-wiki.sh on a temporary copy of the wiki with one page changed.
set -u
REPO="$(cd "$(dirname "$0")/../.." && pwd)"
W="$(mktemp -d)"
trap 'rm -rf "$W"' EXIT
cp -r "$REPO/scripts" "$REPO/wiki" "$W/"
export CTXM_DEVSHELL=1
P=wiki/pages/testing/tiers.md
cd "$W"

# Replaces the first paragraph under the page title.
retitle() {
  awk -v new="$1" '
    titled && !done && NF { print new; done = 1; next }
    /^# / && !titled { titled = 1 }
    { print }
  ' "$P" >"$P.new" && mv "$P.new" "$P"
}

probe() {
  cp "$P.bak" "$P"
  [[ -z "$2" ]] || retitle "$2"
  ./scripts/check-wiki.sh
  echo "$1: exit $?"
}

cp "$P" "$P.bak"
probe "unchanged copy" ""
probe "list opening" '- a list, no summary'
probe "no sentence end" 'No full stop here'
probe "bold opening" '**Tiers** are two levels of checking.'
probe "italic opening" '*Tiers* are two levels of checking.'
probe "star list item" '* star list item.'
