<script lang="ts">
// A warning that stands apart from the cards: a bar and the warning tone's colours around its words. `role` is
// `status` for a state of the whole screen and `note` for a remark on one part of it.
import type { Snippet } from "svelte";

let { role, children }: { role: "status" | "note"; children: Snippet } = $props();
</script>

<p class="warning-note" {role}>{@render children()}</p>

<style>
.warning-note {
  border-left: 4px solid var(--color-warning-border);
  background: var(--badge-warning-bg);
  color: var(--badge-warning-text);
  border-radius: var(--radius-sm);
  padding: var(--space-2) var(--space-3);
}
</style>
