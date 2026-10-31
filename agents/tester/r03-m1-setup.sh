#!/usr/bin/env bash
# 0.3 milestone 1 setup: template "mdt" with a rich Markdown, a hostile Markdown, a .markdown and a non-Markdown fragment.
# Usage: r03-m1-setup.sh <root> <ctxm>
set -euo pipefail
root=$1; ctxm=$2; L=$root/lib/local
mkdir -p "$root/home" "$L/templates/mdt" "$L/fragments/mdt"
[ -d "$root/lib/.git" ] || { env -i PATH="$PATH" HOME="$root/home" CTXM_LIBRARY="$root/lib" "$ctxm" templates >/dev/null 2>&1 || true; }
[ -d "$root/lib/.git" ] || git -C "$root/lib" init -q
for f in rich.md hostile.md long.markdown plain.txt; do printf '[[entry]]\nfragment = "mdt/%s"\ntarget = "%s"\nmerge-type = "replace"\n\n' "$f" "$f" >> "$L/templates/mdt/template.toml"; done
cat > "$L/fragments/mdt/rich.md" <<'MD'
# Title H1

## Sub heading

- one
  - nested a
    - deeper
- two

1. first
2. second

```rust
fn main() { println!("hi"); }
```

| a | b |
|---|---|
| 1 | 2 |

A [good link](https://example.com/x) and a [mail](mailto:a@b.c). A very long line that must wrap in the original view because it is much longer than the window is wide, repeated again and again and again and again and again and again.
MD
printf '# Hostile\n\n<script>window.__pwn=1</script>\n\n<img src=x onerror="window.__pwn=2">\n\n[js](javascript:window.__pwn=3) [data](data:text/html,<script>1</script>) [ok](https://example.com)\n\n![the alt text](https://evil.example/pixel.png)\n\nhidden: a\xe2\x80\xaeb\xe2\x80\x8bc\n\n<b>bold html</b>\n' > "$L/fragments/mdt/hostile.md"
printf '# Long\n\n%s\n' "$(printf 'verylongwordwithoutspaces%.0s' {1..20})" > "$L/fragments/mdt/long.markdown"
printf 'just text\nsecond line\n' > "$L/fragments/mdt/plain.txt"
git -C "$root/lib" add -A >/dev/null; git -C "$root/lib" -c user.name=t -c user.email=t@t commit -qm mdt
