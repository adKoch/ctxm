<script lang="ts">
// A template's entries as its template.toml lists them: links open the linked template, fragments open their file.
// A released version opens no fragment: `getFragment` reads the library as it is now, so its content would show as
// that version's.
import type { Label, TemplateItem } from "../api/types";
import type { Screen } from "../navigation";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import Button from "../ui/Button.svelte";
import Card from "../ui/Card.svelte";

interface Props {
  name: Label;
  items: TemplateItem[];
  /** An earlier version, shown read-only: no Edit template, fragments as text. */
  earlier: boolean;
  open: (screen: Screen) => void;
}

let { name, items, earlier, open }: Props = $props();
</script>

<Card>
  {#snippet header()}
    <h3>Entries</h3>
    {#if !earlier}
      <Button onclick={() => open({ kind: "edit-template", name })}>Edit template</Button>
    {/if}
  {/snippet}
  {#if earlier}
    <p class="muted">Fragments are not opened from a released version: the library shows them as they are now.</p>
  {/if}
  {#if items.length === 0}
    <p>No entries.</p>
  {:else}
    <ol class="items">
      {#each items as item, index (index)}
        <li>
          {#if item.kind === "link"}
            <Badge tone="accent">link</Badge>
            <Button variant="link" onclick={() => open({ kind: "template", name: item.template })}>
              <Shown label={item.template} wrap="anywhere" />
            </Button>
          {:else}
            <Badge tone="info">fragment</Badge>
            {#if earlier}
              <Shown label={item.fragment} wrap="anywhere" />
            {:else}
              <Button variant="link" onclick={() => open({ kind: "fragment", path: item.fragment })}>
                <Shown label={item.fragment} wrap="anywhere" />
              </Button>
            {/if}
            <span class="target">
              <span aria-hidden="true">→</span>
              <Shown label={item.target} wrap="anywhere" />
            </span>
            <Badge>{item.mergeType ?? "default"}</Badge>
            {#if item.render}
              <Badge tone="warning">rendered</Badge>
            {/if}
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</Card>

<style>
h3 {
  margin: 0;
}
.items {
  list-style: none;
  padding: 0;
}
.items li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1) var(--space-2);
  padding: var(--space-2) 0;
  border-bottom: 1px solid var(--color-border);
  min-width: 0;
}
.items li:last-child {
  border-bottom: none;
}
</style>
