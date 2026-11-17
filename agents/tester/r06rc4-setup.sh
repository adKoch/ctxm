#!/usr/bin/env bash
# rc.4: add to a library made by r06m1-setup.sh + r06rc3-setup.sh: a chain (coding), a template forked from coding,
# a diamond (dia-*), a missing link (dangling), a loop (loop-a, loop-b). Usage: r06rc4-setup.sh <root>
set -euo pipefail
G=$1/lib
L=$G/local/templates
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mk() { mkdir -p "$L/$1"; printf '%b' "$2" > "$L/$1/template.toml"; }
mk coding '[[entry]]\nlink = "agents-metawork"\n'
mk dia-top ''
mk dia-left '[[entry]]\nlink = "dia-top"\n'
mk dia-right '[[entry]]\nlink = "dia-top"\n'
mk dia-bottom '[[entry]]\nlink = "dia-left"\n\n[[entry]]\nlink = "dia-right"\n'
mk dangling '[[entry]]\nlink = "no-such-template"\n'
mk loop-a '[[entry]]\nlink = "loop-b"\n'
mk loop-b '[[entry]]\nlink = "loop-a"\n'
git -C "$G" add -A
git -C "$G" commit -qm rc4a
c=$(git -C "$G" rev-parse --short HEAD)
mk codefork "[template]\nforked-from = [\"coding@$c\"]\n"
git -C "$G" add -A
git -C "$G" commit -qm rc4b
