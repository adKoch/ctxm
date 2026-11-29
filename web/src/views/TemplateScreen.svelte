<script lang="ts">
// One template as its template.toml writes it, links not expanded (getTemplate).
import type { Label, Template, Version } from "../lib/api/types";
import EditableDescription from "../lib/description/EditableDescription.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import LineageSections from "../lib/lineage/LineageSections.svelte";
import { setMarkdownHeading } from "../lib/markdown/headings";
import type { Screen, ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Badge from "../lib/ui/Badge.svelte";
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

function chooseVersion(chosen: Version | undefined) {
  context.open(atVersion(chosen));
}

function pickVersion(chosen: Version | undefined) {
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
    <VersionSelector releases={listed.versions} selected={version} choose={pickVersion} focused={selectorFocused} />
  {:catch error}
    <ErrorBox {error} />
  {/await}
  {#await template}
    <p>Loading the template…</p>
  {:then found}
    {#if found.version !== null}
      <ReleasedVersion version={found.version} showLatest={() => chooseVersion(undefined)} />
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

    <Card>
      {#snippet header()}
        <h3>Entries</h3>
        {#if !earlier}
          <Button onclick={() => context.open({ kind: "edit-template", name: found.name })}>Edit template</Button>
        {/if}
      {/snippet}
      {#if earlier}
        <p class="muted">Fragments are not opened from a released version: the library shows them as they are now.</p>
      {/if}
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
                {#if earlier}
                  <Shown label={item.fragment} wrap="anywhere" />
                {:else}
                  <Button variant="link" onclick={() => context.open({ kind: "fragment", path: item.fragment })}>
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
