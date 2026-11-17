<script lang="ts">
// One template's box in the network (REQ-008 §2a.4), centred where the layout puts it: a native button that opens the
// template (a click, or Tab and Enter), or a dashed box for a template not in the library; a problem's red border and
// badge; dimmed when the filter leaves it out. Pressing it may start a drag (`dragging.ts`).
import type { Point } from "../graph/geometry";
import { NODE_HEIGHT, NODE_WIDTH } from "../graph/geometry";
import type { GraphNode } from "../graph/model";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";

let {
  node,
  centre,
  dimmed,
  relations,
  press,
  click,
}: {
  node: GraphNode;
  centre: Point;
  dimmed: boolean;
  /** The box's lines in words, for a screen reader. */
  relations: { id: string; text: string };
  press: (event: PointerEvent) => void;
  click: (event: MouseEvent) => void;
} = $props();

/** The whole name (a box shows two lines of it) and the problem, on hovering a box. */
const hoverText = $derived(node.problem === null ? node.name.shown : `${node.name.shown}\n${node.problem}`);
</script>

<foreignObject
  x={centre.x - NODE_WIDTH / 2}
  y={centre.y - NODE_HEIGHT / 2}
  width={NODE_WIDTH}
  height={NODE_HEIGHT}
  class={{ dimmed }}
  role="presentation"
  onpointerdown={press}
>
  {#if node.inLibrary}
    <button
      type="button"
      class={["node", { problem: node.problem !== null }]}
      aria-describedby={relations.id}
      title={hoverText}
      onclick={click}
    >
      <span class="name"><Shown label={node.name} wrap="anywhere" /></span>
      {#if node.problem !== null}
        <Badge tone="danger">problem</Badge>
      {/if}
    </button>
  {:else}
    <div class="node missing" aria-describedby={relations.id} title={hoverText}>
      <span class="name"><Shown label={node.name} wrap="anywhere" /></span>
      <span class="note">not in the library</span>
    </div>
  {/if}
  <span id={relations.id} hidden>{relations.text}</span>
</foreignObject>

<style>
foreignObject {
  touch-action: none;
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
  cursor: grab;
  user-select: none;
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
/* A dimmed box keeps its background: lines pass behind boxes here, and must not show through one. */
.dimmed .node > :global(*) {
  opacity: 0.35;
}
.dimmed .node,
.dimmed .node.problem {
  border-color: var(--color-border);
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
