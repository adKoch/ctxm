#!/usr/bin/env bash
# rc.7: add to a library made by r06m1 + rc3 + rc4 setups: kid (links both, so it sits in two places), and
# loop-in-1, loop-in-2 (both link loop-a). Usage: r06rc7-setup.sh <root>
set -euo pipefail
L=$1/lib/local/templates
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mk() { mkdir -p "$L/$1"; printf '%b' "$2" > "$L/$1/template.toml"; }
mk kid '[[entry]]\nlink = "both"\n'
mk loop-in-1 '[[entry]]\nlink = "loop-a"\n'
mk loop-in-2 '[[entry]]\nlink = "loop-a"\n'
git -C "$1/lib" add -A
git -C "$1/lib" commit -qm rc7
