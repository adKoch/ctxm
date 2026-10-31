<script lang="ts">
// A Label as the UI displays it: its `shown` form only, as text, with every space kept (a name may hold several, or
// end in one). `raw` is never displayed (docs/api/README.md, Text).
//
// How a name wraps is set here only (a screen's title: PageHeader). Without `wrap` it stays on one line, as `pre`
// does (a table's columns stay readable). `wrap="anywhere"` breaks a long name anywhere rather than widening the
// screen; `wrap="words"` breaks inside a word only where it must, for a table cell whose column must not shrink to
// one character (an `anywhere` text's narrowest width is one character).
import type { Label } from "./api/types";

let { label, wrap }: { label: Label; wrap?: "anywhere" | "words" } = $props();
</script>

<span class={["shown", wrap]}>{label.shown}</span>

<style>
.shown {
  white-space: pre;
  font-family: ui-monospace, monospace;
}
.anywhere,
.words {
  white-space: pre-wrap;
}
.anywhere {
  overflow-wrap: anywhere;
}
.words {
  overflow-wrap: break-word;
}
</style>
