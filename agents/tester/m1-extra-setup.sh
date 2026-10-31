#!/usr/bin/env bash
# Adds to a root made by m4-setup.sh two projects with names hard for an address: spaces + non-ASCII, and markup.
# Usage: m1-extra-setup.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2
run() { env -i PATH="$PATH" HOME="$root/home" CTXM_LIBRARY="$root/lib" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t "$ctxm" "$@"; }
for p in "my ünï proj #1 100%" '<img src=x onerror=alert(1)>&amp;'; do mkdir -p "$root/$p"; echo y | run -C "$root/$p" apply rust >/dev/null 2>&1; done
