<script lang="ts">
// What the lines and boxes of the Library's graph and network mean (REQ-007 §2a.5, REQ-008 §2a.4), in words: a link
// and a fork differ by line style and word, and a fork is also in the forked pill's accent colour (never colour
// alone). `arrows` names the view's own arrowhead markers (`<arrows>-arrow-link`, `<arrows>-arrow-fork`), so the
// samples look like its lines; `children` is the view's own last line.
import type { Snippet } from "svelte";
import Badge from "../../ui/Badge.svelte";

let { arrows, children }: { arrows: "graph" | "network"; children: Snippet } = $props();
</script>

<ul class="legend" aria-label="legend">
  <li>
    <svg width="44" height="12" aria-hidden="true">
      <path class="sample" d="M 2 6 L 40 6" marker-end={`url(#${arrows}-arrow-link)`} />
    </svg>
    links (an arrow from a template to each template it links)
  </li>
  <li>
    <svg width="44" height="12" aria-hidden="true">
      <path class="sample fork" d="M 2 6 L 40 6" marker-end={`url(#${arrows}-arrow-fork)`} />
    </svg>
    forked from (dashed, labelled "forked")
  </li>
  <li><span class="box missing">name</span> not in the library</li>
  <li><Badge tone="danger">problem</Badge> a missing link or a loop</li>
  <li>{@render children()}</li>
</ul>

<style>
.legend {
  list-style: none;
  padding: 0;
  margin: 0 0 var(--space-3);
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-1) var(--space-4);
  font-size: var(--text-sm);
  color: var(--color-text-muted);
}
.legend li {
  display: flex;
  align-items: center;
  gap: var(--space-2);
  min-width: 0;
}
.sample {
  fill: none;
  stroke: var(--color-text-muted);
  stroke-width: 1.5;
}
.fork {
  stroke: var(--badge-accent-text);
  stroke-dasharray: 6 4;
}
.box {
  padding: 0 var(--space-2);
  border: 1px solid var(--color-border-strong);
  border-radius: var(--radius-sm);
  color: var(--color-text);
}
.missing {
  border-style: dashed;
}
</style>
