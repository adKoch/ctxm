<script lang="ts">
// A Label as the UI displays it: its `shown` form only, as text, with every space kept (a name may hold several, or
// end in one). `raw` is never displayed (docs/api/README.md, Text).
import type { Label } from "./api/types";

let { label }: { label: Label } = $props();
</script>

<span class="shown">{label.shown}</span>

<style>
.shown {
  white-space: pre;
  font-family: ui-monospace, monospace;
}
</style>
