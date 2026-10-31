# Web UI hash addresses: what to check (TSK-054 review, 2026-10-31)

- `encodeURIComponent` leaves only `A-Z a-z 0-9 - _ . ! ~ * ' ( )` unescaped, and none of them is in the URL
  fragment percent-encode set (C0 controls, space, `"`, `<`, `>`, `` ` ``). So `location.hash` returns exactly what
  the UI wrote, and comparing `addressOf(screen) === location.hash` is safe.
- `history.state` can only be written by the page's own origin, so Labels kept there are not attacker input. They
  can be out of date, though: a kept entry skips the lookup, so a template or project removed since then shows the
  screen's server error instead of "Not found".
- An entry the UI never wrote state for (a "Not found" view, a failed lookup) gets its depth again from
  `popstate` as `depth + 1`. The Back button's visibility can then drift: it can show on the tab's first entry.
