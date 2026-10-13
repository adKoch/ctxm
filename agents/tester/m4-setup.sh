#!/usr/bin/env bash
# Milestone 4 manual browser check: builds a temporary home, library and three projects
# (conflicted LF + CRLF + tab files, incoming update, missing from disk). Usage: m4-setup.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2
export HOME=$root/home CTXM_LIBRARY=$root/lib
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
mkdir -p "$HOME" "$root"/{game,site,gone}
run() { env -i PATH="$PATH" HOME="$HOME" CTXM_LIBRARY="$CTXM_LIBRARY" GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t "$ctxm" "$@"; }
run library init >/dev/null
L=$CTXM_LIBRARY/local
mkdir -p "$L/templates/rust" "$L/fragments/rust"
cat > "$L/templates/rust/template.toml" <<'T'
[[entry]]
fragment = "rust/CLAUDE.md"
target = "CLAUDE.md"
merge-type = "replace"

[[entry]]
fragment = "rust/win.txt"
target = "win.txt"
merge-type = "replace"

[[entry]]
fragment = "rust/tabs.txt"
target = "tabs.txt"
merge-type = "replace"
T
printf '# Rules\n\nBe precise.\n' > "$L/fragments/rust/CLAUDE.md"
printf 'one\r\ntwo\r\nthree\r\n' > "$L/fragments/rust/win.txt"
printf 'a\n\tb\n\t\tc\n' > "$L/fragments/rust/tabs.txt"
git -C "$CTXM_LIBRARY" add -A >/dev/null
git -C "$CTXM_LIBRARY" commit -qm first
for p in game site gone; do echo y | run -C "$root/$p" apply rust >/dev/null; done
# local edits in game
printf '# Rules\n\nBe careful.\n' > "$root/game/CLAUDE.md"
printf 'one\r\nTWO LOCAL\r\nthree\r\n' > "$root/game/win.txt"
printf 'a\n\tb LOCAL\n\t\tc\n' > "$root/game/tabs.txt"
# local edit in site (local diff)
printf '# Rules\n\nBe precise.\nlocal line\n' > "$root/site/CLAUDE.md"
# library change
printf '# Rules\n\nBe quick.\n' > "$L/fragments/rust/CLAUDE.md"
printf 'one\r\ntwo LIB\r\nthree\r\n' > "$L/fragments/rust/win.txt"
printf 'a\n\tb LIB\n\t\tc\n' > "$L/fragments/rust/tabs.txt"
git -C "$CTXM_LIBRARY" add -A >/dev/null
git -C "$CTXM_LIBRARY" commit -qm second
echo y | run -C "$root/game" update >/dev/null || echo "update rc=$? (2 = conflicts, expected)"
rm -rf "$root/gone"
echo setup done
