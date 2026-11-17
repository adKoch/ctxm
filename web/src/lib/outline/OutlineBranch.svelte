<script lang="ts">
// One level of the library outline (REQ-008 §2a.1–2a.2), and the levels under it: per template a line with its fold
// toggle (when lines sit under it), its "forked" pill, its name opening its page (a native button: click, or Tab and
// Enter), "not in the library", "also under …" on a later appearance, and its problem by badge and words. A folded
// branch keeps its empty list, so the toggle's `aria-controls` names an element.
import { KIND_PILLS } from "../lineage/kinds";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import Button from "../ui/Button.svelte";
import type { ShownNode } from "./filtered";
import type { Folding } from "./folding.svelte";
import OutlineBranch from "./OutlineBranch.svelte";

let {
  nodes,
  folding,
  list = { id: undefined, folded: false },
}: { nodes: ShownNode[]; folding: Folding; list?: { id: string | undefined; folded: boolean } } = $props();

const forkedPill = KIND_PILLS.forked;
</script>

<ul id={list.id} hidden={list.folded} class={["branch", { nested: list.id !== undefined }]}>
  {#if !list.folded}
    {#each nodes as node (node.key)}
      {@const unfolded = folding.isUnfolded(node.key)}
      <li class={{ "path-only": !node.matches }}>
        <div class="line">
          {#if node.children.length > 0}
            <button
              type="button"
              class="toggle"
              aria-label={`templates under ${node.name.shown}`}
              aria-expanded={unfolded}
              aria-controls={folding.listId(node.key)}
              onclick={() => folding.toggle(node.key)}
            ></button>
          {:else}
            <span class="leaf" aria-hidden="true"></span>
          {/if}
          {#if node.forked && forkedPill !== undefined}
            <Badge tone={forkedPill.tone}>{forkedPill.word}</Badge>
          {/if}
          {#if node.inLibrary}
            <Button variant="link" onclick={() => folding.open(node.name)}>
              <Shown label={node.name} wrap="anywhere" />
            </Button>
          {:else}
            <span class="name"><Shown label={node.name} wrap="anywhere" /></span>
            <span class="muted">not in the library</span>
          {/if}
          {#if node.alsoUnder !== null}
            <span class="muted also">
              {#if node.alsoUnder.under === null}
                also at the top
              {:else}
                also under <Shown label={node.alsoUnder.under} wrap="anywhere" />
              {/if}
            </span>
          {/if}
          {#if node.problem !== null}
            <Badge tone="danger">problem</Badge>
            <span class="problem">{node.problem}</span>
          {/if}
        </div>
        {#if node.children.length > 0}
          <OutlineBranch nodes={node.children} {folding} list={{ id: folding.listId(node.key), folded: !unfolded }} />
        {/if}
      </li>
    {/each}
  {/if}
</ul>

<style>
.branch {
  list-style: none;
  margin: 0;
  padding: 0;
}
.nested {
  margin-left: 0.75rem;
  padding-left: var(--space-2);
  border-left: 1px solid var(--color-border);
}
.line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1) var(--space-2);
  padding: var(--space-1) 0;
  min-width: 0;
}
.name,
.muted,
.problem {
  min-width: 0;
}
.problem {
  font-size: var(--text-sm);
  overflow-wrap: anywhere;
}
.toggle,
.leaf {
  flex: none;
  width: 2rem;
  height: 2rem;
}
.toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: none;
  border: none;
  padding: 0;
  color: var(--color-text-muted);
  font: inherit;
  cursor: pointer;
}
.toggle:hover {
  color: var(--color-text);
}
/* The marker says folded or not beside aria-expanded; its alt text is empty, so it is not read out. */
.toggle::before {
  content: "\25B8" / "";
}
.toggle[aria-expanded="true"]::before {
  content: "\25BE" / "";
}
</style>
