#!/usr/bin/env bash
# rc.3: add a template that is forked from two sources and links one, to a library made by r06m1-setup.sh.
# Usage: r06rc3-setup.sh <root>
set -euo pipefail
L=$1/lib
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
c=$(git -C "$L" rev-parse --short HEAD)
mkdir -p "$L/local/templates/forklink"
printf '[template]\nforked-from = ["src-a@%s", "plain@%s"]\n\n[[entry]]\nlink = "agents-metawork"\n' "$c" "$c" > "$L/local/templates/forklink/template.toml"
git -C "$L" add -A
git -C "$L" commit -qm forklink
