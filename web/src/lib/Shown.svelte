<script lang="ts">
// A Label as the UI displays it: its `shown` form only, as text, with every space kept (a name may hold several, or
// end in one). `raw` is never displayed (docs/api/README.md, Text). Or, with `typed`, a name the user typed, shown back
// as code through `typedText` (its hidden characters as `\u{X}`): it is text, not a Label, but wraps the same way.
//
// How a name wraps is set here only (a screen's title: PageHeader). Without `wrap` it stays on one line, as `pre`
// does (a table's columns stay readable). `wrap="anywhere"` breaks a long name anywhere rather than widening the
// screen; `wrap="words"` breaks inside a word only where it must, for a table cell whose column must not shrink to
// one character (an `anywhere` text's narrowest width is one character).
import type { Label } from "./api/types";
import { typedText } from "./visible";

type Props = { label: Label; typed?: never } | { typed: string; label?: never };

let { label, typed, wrap }: Props & { wrap?: "anywhere" | "words" } = $props();
</script>

{#if typed !== undefined}
  <code class={["typed", wrap]}>{typedText(typed)}</code>
{:else if label !== undefined}
  <span class={["shown", wrap]}>{label.shown}</span>
{/if}

<style>
.shown,
.typed {
  white-space: pre;
}
.shown {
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
