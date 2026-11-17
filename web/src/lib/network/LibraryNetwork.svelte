<script lang="ts">
// The whole library as a force-directed network (REQ-008 §2.3–2.4, §2a.4–2a.6; ADR-021): the layered graph's marks
// (a box per template, a solid neutral arrow per link, a dashed "forked" line in the forked pill's accent colour per
// fork, problems, "not in the library", the filter dimming) placed by d3-force from a seeded start, so a library
// opens the same way every visit. It settles with an animation, or at once for users who ask for less motion. A
// box opens its page by a click or Tab and Enter; dragging it moves it and its neighbours until the next visit. It
// scrolls inside its own area, so the page never scrolls sideways.
import type { Label, TemplateSummary } from "../api/types";
import type { Point } from "../graph/geometry";
import { type GraphNode, libraryGraph } from "../graph/model";
import { relationsOf } from "../graph/relations";
import { showsFilter } from "../shell/filter";
import { compareNames } from "../sorting/inherited";
import { BoxDrag } from "./dragging";
import { networkLines } from "./edges";
import { extentOf, networkLayout, type Positions } from "./layout";
import { NetworkMotion } from "./motion";
import NetworkBox from "./NetworkBox.svelte";
import NetworkLegend from "./NetworkLegend.svelte";
import { type Playback, play, prefersReducedMotion } from "./playback";

let {
  templates,
  filter,
  open,
}: { templates: readonly TemplateSummary[]; filter: string; open: (name: Label) => void } = $props();

const graph = $derived(libraryGraph(templates));
const layout = $derived(networkLayout(graph));
/** In name order, the order Tab takes: a network has no reading order of its own. */
const nodes = $derived([...graph.nodes].sort((one, other) => compareNames(one.key, other.key)));
const shownName = $derived(new Map(graph.nodes.map((node) => [node.key, node.name.shown])));
let positions = $state.raw<Positions>(new Map());
const lines = $derived(networkLines(graph.edges, positions));
const room = $derived(extentOf(positions));
const drag = new BoxDrag();
let motion: NetworkMotion | undefined;
let playback: Playback | undefined;

$effect(() => {
  const settling = layout;
  const reduced = prefersReducedMotion();
  motion = new NetworkMotion({ layout: settling, edges: graph.edges, reduced, show });
  if (reduced) {
    show(settling.settled);
  } else {
    show(settling.frames[0] ?? settling.settled);
    playback = play(settling.frames, show);
  }
  return () => {
    playback?.stop();
    motion?.stop();
  };
});

function show(next: Positions): void {
  positions = next;
}

function centreOf(key: string): Point {
  return positions.get(key) ?? { x: 0, y: 0 };
}

function press(event: PointerEvent, key: string): void {
  if (event.button !== 0 || motion === undefined) {
    return;
  }
  finishOpening();
  drag.press({ key, motion, pointer: pointerOf(event), centre: centreOf(key) });
}

/** A box grabbed while the network is still settling jumps the animation to its end, the picture a drag starts from. */
function finishOpening(): void {
  if (playback !== undefined) {
    playback.stop();
    playback = undefined;
    show(layout.settled);
  }
}

function pointerOf(event: PointerEvent): Point {
  return { x: event.clientX, y: event.clientY };
}

function opened(event: MouseEvent, name: Label): void {
  if (drag.opens(event)) {
    open(name);
  }
}

function dimmed(key: string): boolean {
  return !showsFilter(shownName.get(key) ?? key, filter);
}

function relationsText(node: GraphNode): string {
  return relationsOf(node, graph.edges, (key) => shownName.get(key) ?? key);
}
</script>

<svelte:window
  onpointermove={(event) => drag.move(pointerOf(event))}
  onpointerup={() => drag.release()}
  onpointercancel={() => drag.release()}
/>

<NetworkLegend />
<div class="network-area" role="group" aria-label="library network">
  <svg width={Math.max(layout.width, room.width)} height={Math.max(layout.height, room.height)} class="network">
    <title>How the library's templates link and fork</title>
    <defs>
      <marker
        id="network-arrow-link"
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
        id="network-arrow-fork"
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
      {#each lines as line (`${line.edge.from}\n${line.edge.to}\n${line.edge.kind}`)}
        {@const kind = line.edge.kind}
        <g class={["edge", `edge-${kind}`, { dimmed: dimmed(line.edge.from) || dimmed(line.edge.to) }]}>
          <path d={line.path} marker-end={`url(#network-arrow-${kind})`} />
          {#if kind === "fork"}
            <text
              class="fork-label"
              x={line.middle.x}
              y={line.middle.y}
              text-anchor="middle"
              dominant-baseline="middle"
            >
              forked
            </text>
          {/if}
        </g>
      {/each}
    </g>
    {#each nodes as node, index (node.key)}
      <NetworkBox
        {node}
        centre={centreOf(node.key)}
        dimmed={dimmed(node.key)}
        relations={{ id: `network-relations-${index}`, text: relationsText(node) }}
        press={(event) => press(event, node.key)}
        click={(event) => opened(event, node.name)}
      />
    {/each}
  </svg>
</div>

<style>
.network-area {
  overflow: auto;
  max-width: 100%;
  max-height: 75vh;
  border: 1px solid var(--color-border);
  border-radius: var(--radius);
  background: var(--color-bg);
}
.network {
  display: block;
  margin: 0 auto;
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
.edge.dimmed {
  opacity: 0.35;
}
</style>
