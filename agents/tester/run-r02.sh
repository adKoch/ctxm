#!/usr/bin/env bash
# The 0.2 browser tier in one go: one fresh root (m4 + hostile + m1 setups) for the three 0.2 drivers, and a second and third fresh
# root for the 0.1 browser check (m4-browser resolves the conflicts; MORE=1 drives preview, compose and the hostile project), all four in parallel.
# Usage: run-r02.sh <scratch> [ctxm]   Output: <scratch>/{nav,ui,look,m4,m4more}.out, shots in <scratch>/shots.
# Needs node 24 and google-chrome (run inside nix develop).
set -uo pipefail
T=$(cd "$(dirname "$0")" && pwd); W=$(cd "$T/../.." && pwd)
S=${1:?scratch dir}; C=${2:-$W/target/debug/ctxm}
rm -rf "$S"; mkdir -p "$S/shots" "$S/a" "$S/b" "$S/c" "$S/d"
"$T/m4-setup.sh" "$S/a" "$C" >/dev/null 2>&1; "$T/m4-hostile-setup.sh" "$S/a" "$C" >/dev/null 2>&1; "$T/m1-setup.sh" "$S/a" "$C" >/dev/null 2>&1
"$T/m4-setup.sh" "$S/b" "$C" >/dev/null 2>&1; "$T/m4-hostile-setup.sh" "$S/b" "$C" >/dev/null 2>&1
"$T/m4-setup.sh" "$S/c" "$C" >/dev/null 2>&1; "$T/m4-hostile-setup.sh" "$S/c" "$C" >/dev/null 2>&1
cd "$W" || exit 1
for d in nav ui look; do node "$T/m1-$d.mjs" "$S/a" "$C" "$S/shots" > "$S/$d.out" 2>&1 & done
node "$T/m4-browser.mjs" "$S/b" "$C" "$S/shots" > "$S/m4.out" 2>&1 &
MORE=1 node "$T/m4-browser.mjs" "$S/c" "$C" "$S/shots" > "$S/m4more.out" 2>&1 &
(R5=$S/d; mkdir -p "$R5"; "$T/m4-setup.sh" "$R5" "$C" >/dev/null 2>&1; "$T/m4-hostile-setup.sh" "$R5" "$C" >/dev/null 2>&1; "$T/m1-setup.sh" "$R5" "$C" >/dev/null 2>&1; node "$T/m5-width.mjs" "$R5" "$C" "$S/shots" > "$S/width.out" 2>&1) &
wait
for f in nav ui look width m4 m4more; do printf '%s: ' "$f"; tail -n 3 "$S/$f.out" | tr '\n' ' '; echo; done
grep -h "^FAIL" "$S"/{nav,ui,look,width}.out
E() { env -i PATH="$PATH" HOME="$S/b/home" CTXM_LIBRARY="$S/b/lib" "$C" "$@"; }
echo "--- ctxm status game after m4 (all resolved: no conflicts expected)"; E -C "$S/b/game" status; echo "rc=$?"
