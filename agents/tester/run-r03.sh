#!/usr/bin/env bash
# The 0.3 browser tier in one go: fresh roots, all drivers in parallel against the given ctxm (the packaged one for the release).
# Usage: run-r03.sh <scratch> <ctxm>   Output: <scratch>/*.out, shots in <scratch>/shots.  Needs node 24 and google-chrome (nix develop).
set -uo pipefail
T=$(cd "$(dirname "$0")" && pwd); W=$(cd "$T/../.." && pwd)
S=${1:?scratch dir}; C=$(realpath "${2:?ctxm}")
rm -rf "$S"; mkdir -p "$S/shots"
for r in m1 fb m2 fin old r02; do mkdir -p "$S/$r"; "$T/m4-setup.sh" "$S/$r" "$C" >/dev/null 2>&1; "$T/m4-hostile-setup.sh" "$S/$r" "$C" >/dev/null 2>&1
  [ "$r" = r02 ] || { "$T/r03-m1-setup.sh" "$S/$r" "$C" >/dev/null 2>&1; "$T/r03-m2-setup.sh" "$S/$r" >/dev/null 2>&1; }; done
"$T/m1-setup.sh" "$S/r02" "$C" >/dev/null 2>&1
cd "$W" || exit 1
node "$T/r03-m1.mjs" "$S/m1" "$C" "$S/shots" > "$S/r03-m1.out" 2>&1 &
node "$T/r03-m1-fallback.mjs" "$S/fb" "$C" "$S/shots" > "$S/r03-fallback.out" 2>&1 &
node "$T/r03-m2.mjs" "$S/m2" "$C" "$S/shots" > "$S/r03-m2.out" 2>&1 &
node "$T/r03-final.mjs" "$S/fin" "$C" "$S/shots" > "$S/r03-final.out" 2>&1 &
MORE=1 node "$T/m4-browser.mjs" "$S/old" "$C" "$S/shots" > "$S/m4more.out" 2>&1 &
for d in nav ui look; do node "$T/m1-$d.mjs" "$S/r02" "$C" "$S/shots" > "$S/$d.out" 2>&1 & done
wait
for f in r03-m1 r03-fallback r03-m2 r03-final nav ui look m4more; do printf '%s: ' "$f"; tail -n 2 "$S/$f.out" | tr '\n' ' '; echo; done
grep -h "^FAIL" "$S"/*.out
