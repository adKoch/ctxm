<script lang="ts">
// The whole library as a graph (REQ-007 §2.4, §2a.4–2a.6): a box per template, a solid arrow for each link and a
// dashed, labelled one for each fork in the forked pill's accent colour (amendment 1.2; never colour alone, §3),
// bases on top. A template's box opens its page, by a click or Tab and Enter; a missing template is a box that says
// so; templates the filter does not match are dimmed. It scrolls inside its own area, so the page never scrolls
// sideways.
import type { Label, TemplateSummary } from "../api/types";
import Shown from "../Shown.svelte";
import { showsFilter } from "../shell/filter";
import Badge from "../ui/Badge.svelte";
import { drawing, NODE_HEIGHT, NODE_WIDTH } from "./drawing";
import GraphLegend from "./GraphLegend.svelte";
import { type GraphNode, libraryGraph } from "./model";
import { relationsOf } from "./relations";

let {
  templates,
  filter,
  open,
}: { templates: readonly TemplateSummary[]; filter: string; open: (name: Label) => void } = $props();

const graph = $derived(libraryGraph(templates));
const drawn = $derived(drawing(graph));
const shownName = $derived(new Map(graph.nodes.map((node) => [node.key, node.name.shown])));

function dimmed(key: string): boolean {
  return !showsFilter(shownName.get(key) ?? key, filter);
}

/** The whole name (a box shows two lines of it) and the problem, on hovering a box. */
function hoverText(node: GraphNode): string {
  return node.problem === null ? node.name.shown : `${node.name.shown}\n${node.problem}`;
}
</script>

<GraphLegend />
<div class="graph-area" role="group" aria-label="library graph">
  <svg width={drawn.width} height={drawn.height} class="graph">
    <title>How the library's templates link and fork</title>
    <defs>
      <marker
        id="graph-arrow-link"
        viewBox="0 0 10 10"
        refX="9"
        refY="5"
        markerWidth="8"
        markerHeight="8"
        orient="auto"
      >
        <path class="arrow-link" d="M 0 0 L 10 5 L 0 10 z" />
      </marker>
      <marker
        id="graph-arrow-fork"
        viewBox="0 0 10 10"
        refX="9"
        refY="5"
        markerWidth="8"
        markerHeight="8"
        orient="auto"
      >
        <path class="arrow-fork" d="M 1 1 L 9 5 L 1 9" />
      </marker>
    </defs>
    <g aria-hidden="true">
      {#each drawn.edges as edge (`${edge.from}\n${edge.to}\n${edge.kind}`)}
        <g class={["edge", `edge-${edge.kind}`, { dimmed: dimmed(edge.from) || dimmed(edge.to) }]}>
          <path d={edge.path} marker-end={`url(#graph-arrow-${edge.kind})`} />
          {#if edge.kind === "fork"}
            <text
              class="fork-label"
              x={edge.middle.x}
              y={edge.middle.y}
              text-anchor="middle"
              dominant-baseline="middle"
            >
              forked
            </text>
          {/if}
        </g>
      {/each}
    </g>
    {#each drawn.nodes as node, index (node.key)}
      {@const relationsId = `graph-relations-${index}`}
      <foreignObject x={node.x} y={node.y} width={NODE_WIDTH} height={NODE_HEIGHT} class={{ dimmed: dimmed(node.key) }}>
        {#if node.inLibrary}
          <button
            type="button"
            class={["node", { problem: node.problem !== null }]}
            aria-describedby={relationsId}
            title={hoverText(node)}
            onclick={() => open(node.name)}
          >
            <span class="name"><Shown label={node.name} wrap="anywhere" /></span>
            {#if node.problem !== null}
              <Badge tone="danger">problem</Badge>
            {/if}
          </button>
        {:else}
          <div class="node missing" aria-describedby={relationsId} title={hoverText(node)}>
            <span class="name"><Shown label={node.name} wrap="anywhere" /></span>
            <span class="note">not in the library</span>
          </div>
        {/if}
        <span id={relationsId} hidden>{relationsOf(node, graph.edges, (key) => shownName.get(key) ?? key)}</span>
      </foreignObject>
    {/each}
  </svg>
</div>

<style>
.graph-area {
  overflow: auto;
  max-width: 100%;
  max-height: 75vh;
  border: 1px solid var(--color-border);
  border-radius: var(--radius);
  background: var(--color-bg);
}
.graph {
  display: block;
}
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
.dimmed {
  opacity: 0.35;
}
.node {
  box-sizing: border-box;
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  justify-content: center;
  gap: var(--space-1);
  padding: var(--space-1) var(--space-2);
  overflow: hidden;
  text-align: left;
  font-size: var(--text-sm);
  color: var(--color-text);
  background: var(--color-surface);
  border: 1px solid var(--color-border-strong);
  border-radius: var(--radius);
}
button.node {
  cursor: pointer;
}
button.node:focus-visible {
  outline-offset: -3px;
}
button.node:hover {
  background: var(--color-button-hover);
}
.node.problem {
  border-color: var(--color-problem);
}
.node.missing {
  background: var(--color-bg);
  border-style: dashed;
}
.name {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 2;
  line-clamp: 2;
  overflow: hidden;
  max-width: 100%;
}
.note {
  color: var(--color-text-muted);
}
</style>
