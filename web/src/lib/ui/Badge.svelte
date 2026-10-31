<script lang="ts">
// A small label in a tone's colours; the word is its content, so colour is never the only sign. StatusBadge is the
// one for a file state.
import type { Snippet } from "svelte";
import type { Tone } from "./status";

let { tone = "neutral", children }: { tone?: Tone; children: Snippet } = $props();
</script>

<span class={["badge", `badge-${tone}`]}>{@render children()}</span>

<style>
.badge {
  display: inline-block;
  font-size: var(--text-sm);
  font-weight: 600;
  line-height: var(--leading-tight);
  white-space: nowrap;
  border: 1px solid currentColor;
  border-radius: var(--radius-pill);
  padding: 0.1em var(--space-2);
}
.badge-danger {
  background: var(--badge-danger-bg);
  color: var(--badge-danger-text);
}
.badge-warning {
  background: var(--badge-warning-bg);
  color: var(--badge-warning-text);
}
.badge-success {
  background: var(--badge-success-bg);
  color: var(--badge-success-text);
}
.badge-neutral {
  background: var(--badge-neutral-bg);
  color: var(--badge-neutral-text);
}
.badge-accent {
  background: var(--badge-accent-bg);
  color: var(--badge-accent-text);
}
.badge-info {
  background: var(--badge-info-bg);
  color: var(--badge-info-text);
}
</style>
