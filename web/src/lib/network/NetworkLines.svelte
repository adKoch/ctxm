<script lang="ts">
// The network's lines and their arrowheads (REQ-008 §2a.4): a solid, neutral arrow per link and a dashed, labelled
// line in the forked pill's accent colour per fork (never colour alone); dimmed when the filter leaves out either
// end. Hidden from screen readers: each box says its lines in words. `NetworkLegend.svelte` uses these markers.
import type { NetworkLine } from "./edges";

let { lines, dimmed }: { lines: readonly NetworkLine[]; dimmed: (key: string) => boolean } = $props();
</script>

<defs>
  <marker id="network-arrow-link" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto">
    <path class="arrow-link" d="M 0 0 L 10 5 L 0 10 z" />
  </marker>
  <marker id="network-arrow-fork" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="8" markerHeight="8" orient="auto">
    <path class="arrow-fork" d="M 1 1 L 9 5 L 1 9" />
  </marker>
</defs>
<g aria-hidden="true">
  {#each lines as line (`${line.edge.from}\n${line.edge.to}\n${line.edge.kind}`)}
    {@const kind = line.edge.kind}
    <g class={["edge", `edge-${kind}`, { dimmed: dimmed(line.edge.from) || dimmed(line.edge.to) }]}>
      <path d={line.path} marker-end={`url(#network-arrow-${kind})`} />
      {#if kind === "fork"}
        <text class="fork-label" x={line.middle.x} y={line.middle.y} text-anchor="middle" dominant-baseline="middle">
          forked
        </text>
      {/if}
    </g>
  {/each}
</g>

<style>
.edge path {
  fill: none;
  stroke: var(--color-text-muted);
  stroke-width: 1.5;
}
.edge-fork path {
  stroke: var(--badge-accent-text);
  stroke-dasharray: 6 4;
}
.arrow-link {
  fill: var(--color-text-muted);
}
.arrow-fork {
  fill: none;
  stroke: var(--badge-accent-text);
  stroke-width: 1.5;
}
.fork-label {
  font-size: var(--text-sm);
  fill: var(--badge-accent-text);
  stroke: var(--color-bg);
  stroke-width: 4px;
  paint-order: stroke;
}
.edge.dimmed {
  opacity: 0.35;
}
</style>
