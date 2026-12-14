<script lang="ts">
// The flattened template: every link resolved, entries in apply order, the merged variable defaults, and optional
// preset selection with rendered target paths and unrendered-target markers (previewTemplate; the CLI's `ctxm show`).
import type { Label } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { Screen, ScreenContext } from "../lib/navigation";
import { routeAt } from "../lib/routes";
import Shown from "../lib/Shown.svelte";
import PresetSelector from "../lib/template-page/PresetSelector.svelte";
import { askPresetFocus, forgetPresetFocus, presetFocusAsked } from "../lib/template-page/preset-focus";
import Badge from "../lib/ui/Badge.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";

let { context, name, presets }: { context: ScreenContext; name: Label; presets?: string[] } = $props();

function presetsOf(given: string[] | undefined): string[] {
  if (given !== undefined) {
    return [...given];
  }
  const route = routeAt(window.location.hash);
  return route?.kind === "preview" && route.presets !== undefined ? [...route.presets] : [];
}

const selected = $derived(presetsOf(presets));
const template = $derived(context.api.getTemplate(name.raw).catch(() => null));
const flattened = $derived(context.api.previewTemplate(name.raw, undefined, selected));
// For the header, which says nothing on a failure: the screen's body shows the error.
const flattenedOrNothing = $derived(flattened.catch(() => null));

const focusedTarget = presetFocusAsked();
forgetPresetFocus();

function choosePresets(next: string[], focusTarget: string) {
  const screen: Screen = next.length === 0 ? { kind: "preview", name } : { kind: "preview", name, presets: [...next] };
  context.open(screen, () => askPresetFocus(focusTarget));
}
</script>

<section aria-labelledby="preview-title">
  <PageHeader id="preview-title">
    {#snippet title()}
      Preview of <Shown label={name} />
    {/snippet}
    {#snippet subtitle()}
      {#await flattenedOrNothing then found}
        {#if found}
          Library commit <code>{found.commit.slice(0, 12)}</code>; entries in the order they apply.
          {#if found.presets.length > 0}
            Presets:
            {#each found.presets as preset, index (preset.raw)}
              {index > 0 ? ", " : ""}<Shown label={preset} wrap="anywhere" />
            {/each}
          {/if}
        {/if}
      {/await}
    {/snippet}
  </PageHeader>
  {#await template then detail}
    {#if detail !== null}
      <PresetSelector available={detail.presets} {selected} choose={choosePresets} {focusedTarget} />
    {/if}
  {/await}
  {#await flattened}
    <p>Flattening…</p>
  {:then found}
    <Card>
      {#snippet header()}
        <h3>Entries</h3>
      {/snippet}
      {#if found.entries.length === 0}
        <p>Nothing to apply.</p>
      {:else}
        <div class="scroll">
          <table class="entries">
            <thead>
              <tr>
                <th>#</th>
                <th>Target</th>
                <th>Fragment</th>
                <th>Merge type</th>
                <th>Variables</th>
                <th>From</th>
              </tr>
            </thead>
            <tbody>
              {#each found.entries as entry, index (index)}
                <tr>
                  <td>{index + 1}</td>
                  <td>
                    <span class="target-cell">
                      <Shown label={entry.target} />
                      {#if entry.unrendered}
                        <Badge tone="warning">unrendered target</Badge>
                      {/if}
                    </span>
                  </td>
                  <td>
                    <Button variant="link" onclick={() => context.open({ kind: "fragment", path: entry.fragment })}>
                      <Shown label={entry.fragment} />
                    </Button>
                  </td>
                  <td><Badge>{entry.mergeType}</Badge></td>
                  <td>
                    {#if entry.rendered}
                      <Badge tone="warning">rendered</Badge>
                    {:else}
                      <span class="muted">plain</span>
                    {/if}
                  </td>
                  <td><Shown label={entry.source} /></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
        {#if found.entries.some((entry) => entry.unrendered)}
          <p class="muted unrendered-note">
            Targets marked <strong>unrendered target</strong> reference a variable that is not set by this template or
            the chosen presets.
          </p>
        {/if}
      {/if}
    </Card>
    {#if found.variables.length > 0}
      <Card>
        {#snippet header()}
          <h3>Variables (merged defaults)</h3>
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
/* The table keeps its columns readable (its names do not wrap) and scrolls inside its card in a narrow window. */
.scroll {
  overflow-x: auto;
}
.entries {
  width: 100%;
  overflow-wrap: normal;
}
.entries th {
  font-size: var(--text-sm);
  color: var(--color-text-muted);
  white-space: nowrap;
}
.target-cell {
  display: inline-flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1) var(--space-2);
}
.unrendered-note {
  margin-bottom: 0;
  font-size: var(--text-sm);
}
</style>
