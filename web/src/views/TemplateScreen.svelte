<script lang="ts">
// One template as its template.toml writes it, links not expanded (getTemplate).
import type { Label, Template, Version } from "../lib/api/types";
import EditableDescription from "../lib/description/EditableDescription.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import LineageSections from "../lib/lineage/LineageSections.svelte";
import { setMarkdownHeading } from "../lib/markdown/headings";
import type { Screen, ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import TemplateEntries from "../lib/template-page/TemplateEntries.svelte";
import TemplatePresets from "../lib/template-page/TemplatePresets.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import ReleasedVersion from "../lib/versions/ReleasedVersion.svelte";
import { askSelectorFocus, forgetSelectorFocus, selectorFocusAsked } from "../lib/versions/selector-focus";
import VersionSelector from "../lib/versions/VersionSelector.svelte";

/** `version`: an earlier version, shown read-only; none for the latest (REQ-010 §2.7). */
let { context, name, version }: { context: ScreenContext; name: Label; version?: Version } = $props();

// The description sits under its card's `h3`, so its `#` is an `h4`.
setMarkdownHeading(4);

const template = $derived(context.api.getTemplate(name.raw, version));
const releases = $derived(context.api.listTemplateVersions(name.raw));
// Only the latest can change: the server refuses a write that follows an earlier version, so no control is offered.
const earlier = $derived(version !== undefined);
// For the header's actions, offered once the template is read: the screen's body shows a failure.
const templateOrNothing = $derived(template.catch(() => null));

// The library's commit after this screen's last save: the next save is read at it (a save moves the library on).
let savedAt: { template: string; commit: string } | null = null;

const selectorFocused = selectorFocusAsked();
forgetSelectorFocus();

/**
 * Opens the template at a version, none for the latest. The control that asked (the selector, "Show the latest") goes
 * with this screen, so the new screen's selector takes the focus (web-ui rule 11).
 */
function openVersionFocusingSelector(chosen: Version | undefined) {
  context.open(atVersion(chosen), askSelectorFocus);
}

function atVersion(chosen: Version | undefined): Screen {
  return chosen === undefined ? { kind: "template", name } : { kind: "template", name, version: chosen };
}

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
        {#if found && !earlier}
          <Button variant="primary" onclick={() => context.open({ kind: "preview", name: found.name })}>
            Preview flattened
          </Button>
        {/if}
        <!-- Composing writes a new template, no part of this one, so a released version offers it too. -->
        {#if found}
          <Button onclick={() => context.open({ kind: "compose" })}>Compose a template</Button>
        {/if}
      {/await}
    {/snippet}
  </PageHeader>
  {#await releases}
    <p>Loading the versions…</p>
  {:then listed}
    <VersionSelector
      releases={listed.versions}
      selected={version}
      choose={openVersionFocusingSelector}
      focused={selectorFocused}
    />
  {:catch error}
    <ErrorBox {error} />
  {/await}
  {#await template}
    <p>Loading the template…</p>
  {:then found}
    {#if found.version !== null}
      <ReleasedVersion version={found.version} showLatest={() => openVersionFocusingSelector(undefined)} />
    {/if}
    <Card>
      {#snippet header()}
        <h3>Description</h3>
      {/snippet}
      <EditableDescription
        description={found.description}
        owner={found.name.shown}
        nonce={context.nonce}
        save={earlier ? undefined : (text) => saveDescription(found, text)}
      />
    </Card>
    {#if found.lineage.ancestors.length > 0 || found.lineage.problem !== null}
      <Card label="inherits from">
        <LineageSections
          ancestors={found.lineage.ancestors}
          open={(linked) => context.open({ kind: "template", name: linked })}
          level={3}
        />
        {#if found.lineage.problem !== null}
          <p class="problem">{found.lineage.problem}</p>
        {/if}
      </Card>
    {/if}

    <TemplateEntries name={found.name} items={found.items} {earlier} open={context.open} />

    <TemplatePresets presets={found.presets} />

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
</style>
