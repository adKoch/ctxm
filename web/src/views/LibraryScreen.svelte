<script lang="ts">
// Browse: where the library is and its templates as cards, each with its description's first line (getLibrary,
// listTemplates).
import { firstLine } from "../lib/description/first-line";
import ErrorBox from "../lib/ErrorBox.svelte";
import LineageList from "../lib/lineage/LineageList.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import FilterBox from "../lib/shell/FilterBox.svelte";
import { narrowed } from "../lib/shell/filter";
import NoMatch from "../lib/shell/NoMatch.svelte";
import { focusFilterField } from "../lib/shortcuts-focus";
import Badge from "../lib/ui/Badge.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";

let { context }: { context: ScreenContext } = $props();

const library = $derived(context.api.getLibrary());
const templates = $derived(context.api.listTemplates());
// For the header, which says nothing on a failure: the ErrorBox below it shows the error.
const libraryOrNothing = $derived(library.catch(() => null));

let filter = $state("");

function clearFilter() {
  filter = "";
  focusFilterField();
}
</script>

<section aria-labelledby="library-title">
  <PageHeader id="library-title">
    {#snippet title()}
      Library
    {/snippet}
    {#snippet subtitle()}
      {#await libraryOrNothing}
        Loading the library…
      {:then found}
        {#if found}
          <span class="library">
            <Shown label={found.path} wrap="anywhere" />
            <span class="muted">({found.origin}, commit <code>{found.commit.slice(0, 12)}</code>)</span>
          </span>
        {/if}
      {/await}
    {/snippet}
    {#snippet actions()}
      <Button variant="primary" onclick={() => context.open({ kind: "new-template" })}>New template</Button>
      <Button onclick={() => context.open({ kind: "compose" })}>Compose a template</Button>
    {/snippet}
  </PageHeader>
  {#await library catch error}
    <ErrorBox {error} />
  {/await}

  <h3>Templates</h3>
  <FilterBox bind:value={filter} label="Filter templates" />
  {#await templates}
    <p>Loading templates…</p>
  {:then list}
    {@const shown = narrowed(list.templates, filter, (template) => template.name.shown)}
    {#if list.templates.length === 0}
      <p>The library has no templates yet.</p>
    {:else if shown.length === 0}
      <NoMatch {filter} thing="template" clear={clearFilter} />
    {:else}
      <ul class="templates">
        {#each shown as template (template.name.raw)}
          <li>
            <Card label={`template ${template.name.shown}`}>
              {#snippet header()}
                <Button variant="link" onclick={() => context.open({ kind: "template", name: template.name })}>
                  <Shown label={template.name} wrap="anywhere" />
                </Button>
                {#if template.madeByCopy}
                  <Badge tone="accent">copy</Badge>
                {/if}
                {#if template.problem !== null}
                  <Badge tone="danger">problem</Badge>
                {/if}
              {/snippet}
              {@const summary = template.description && firstLine(template.description)}
              {#if summary}
                <p class="description"><Shown label={summary} wrap="anywhere" /></p>
              {:else}
                <p class="muted">No description.</p>
              {/if}
              {#if template.problem !== null}
                <p class="problem">{template.problem}</p>
              {/if}
              {#if template.lineage !== null && template.lineage.ancestors.length > 0}
                <section class="inherits" aria-label="inherits from">
                  <h4>Inherits from</h4>
                  <LineageList ancestors={template.lineage.ancestors} />
                </section>
              {/if}
            </Card>
          </li>
        {/each}
      </ul>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

<style>
.templates {
  list-style: none;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 18rem), 1fr));
  gap: 0 var(--space-4);
}
.templates li {
  display: flex;
  min-width: 0;
}
.templates li > :global(.card) {
  flex: 1;
}
.description :global(.shown) {
  font-family: inherit;
}
.inherits {
  border-top: 1px solid var(--color-border);
  margin-top: var(--space-2);
  padding-top: var(--space-2);
}
.inherits h4 {
  margin: 0;
  font-size: var(--text-sm);
  color: var(--color-text-muted);
}
</style>
