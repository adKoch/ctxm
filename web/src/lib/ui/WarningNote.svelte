<script lang="ts">
// A warning that stands apart from the cards: a bar and the warning tone's colours around its words. `role` is
// `status` for a state of the whole screen and `note` for a remark on one part of it. `hook` is a class tests find
// the note by. A global rule of that name still matches it (`.mark` in app.css sets a colour); the note's scoped
// rule is the more specific, so its own colours win.
import type { Snippet } from "svelte";

let { role, hook = "", children }: { role: "status" | "note"; hook?: string; children: Snippet } = $props();
</script>

<p class="warning-note {hook}" {role}>{@render children()}</p>

<style>
.warning-note {
  border-left: 4px solid var(--color-warning-border);
  background: var(--badge-warning-bg);
  color: var(--badge-warning-text);
  border-radius: var(--radius-sm);
  padding: var(--space-2) var(--space-3);
}
</style>
