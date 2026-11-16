<script lang="ts">
// One template as its template.toml writes it, links not expanded (getTemplate).
import type { Label, Template } from "../lib/api/types";
import EditableDescription from "../lib/description/EditableDescription.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import LineageList from "../lib/lineage/LineageList.svelte";
import { setMarkdownHeading } from "../lib/markdown/headings";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Badge from "../lib/ui/Badge.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";

let { context, name }: { context: ScreenContext; name: Label } = $props();

// The description sits under its card's `h3`, so its `#` is an `h4`.
setMarkdownHeading(4);

const template = $derived(context.api.getTemplate(name.raw));
// For the header's actions, offered once the template is read: the screen's body shows a failure.
const templateOrNothing = $derived(template.catch(() => null));

// The library's commit after this screen's last save: the next save is read at it (a save moves the library on).
let savedAt: { template: string; commit: string } | null = null;

// Every template the library lists is local until subscriptions come (ADR-005), so each one offers Edit.
async function saveDescription(found: Template, text: string): Promise<Label> {
  const readAt = savedAt?.template === found.name.raw ? savedAt.commit : found.commit;
  const saved = await context.api.setTemplateDescription({ name: found.name.raw, readAt, description: text });
  savedAt = { template: found.name.raw, commit: saved.commit };
  return saved.description;
}
</script>

<section aria-labelledby="template-title">
  <PageHeader id="template-title">
    {#snippet title()}
      Template <Shown label={name} />
    {/snippet}
    {#snippet actions()}
      {#await templateOrNothing then found}
        {#if found}
          <Button variant="primary" onclick={() => context.open({ kind: "preview", name: found.name })}>
            Preview flattened
          </Button>
          <Button onclick={() => context.open({ kind: "compose" })}>Compose a template</Button>
        {/if}
      {/await}
    {/snippet}
  </PageHeader>
  {#await template}
    <p>Loading the template…</p>
  {:then found}
    <Card>
      {#snippet header()}
        <h3>Description</h3>
      {/snippet}
      <EditableDescription
        description={found.description}
        owner={found.name.shown}
        nonce={context.nonce}
        save={(text) => saveDescription(found, text)}
      />
    </Card>
    {#if found.lineage.ancestors.length > 0 || found.lineage.problem !== null}
      <Card label="inherits from">
        {#snippet header()}
          <h3>Inherits from</h3>
        {/snippet}
        <LineageList
          ancestors={found.lineage.ancestors}
          open={(linked) => context.open({ kind: "template", name: linked })}
        />
        {#if found.lineage.problem !== null}
          <p class="problem">{found.lineage.problem}</p>
        {/if}
      </Card>
    {/if}
    {#if found.forkedFrom.length > 0}
      <Card>
        {#snippet header()}
          <h3>Copied from</h3>
        {/snippet}
        <ul class="forked">
          {#each found.forkedFrom as source (source.raw)}
            <li><Shown label={source} wrap="anywhere" /></li>
          {/each}
        </ul>
      </Card>
    {/if}

    <Card>
      {#snippet header()}
        <h3>Entries</h3>
        <Button onclick={() => context.open({ kind: "edit-template", name: found.name })}>Edit template</Button>
      {/snippet}
      {#if found.items.length === 0}
        <p>No entries.</p>
      {:else}
        <ol class="items">
          {#each found.items as item, index (index)}
            <li>
              {#if item.kind === "link"}
                <Badge tone="accent">link</Badge>
                <Button variant="link" onclick={() => context.open({ kind: "template", name: item.template })}>
                  <Shown label={item.template} wrap="anywhere" />
                </Button>
              {:else}
                <Badge tone="info">fragment</Badge>
                <Button variant="link" onclick={() => context.open({ kind: "fragment", path: item.fragment })}>
                  <Shown label={item.fragment} wrap="anywhere" />
                </Button>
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

    {#if found.variables.length > 0}
      <Card>
        {#snippet header()}
          <h3>Variables</h3>
        {/snippet}
        <dl class="variables">
          {#each found.variables as variable (variable.name.raw)}
            <dt><Shown label={variable.name} wrap="anywhere" /></dt>
            <dd><Shown label={variable.value} wrap="anywhere" /></dd>
          {/each}
        </dl>
      </Card>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

<style>
h3 {
  margin: 0;
}
.items,
.forked {
  list-style: none;
  padding: 0;
}
.items li,
.forked li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1) var(--space-2);
  padding: var(--space-2) 0;
  border-bottom: 1px solid var(--color-border);
  min-width: 0;
}
.items li:last-child,
.forked li:last-child {
  border-bottom: none;
}
</style>
