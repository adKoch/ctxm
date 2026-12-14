<script lang="ts">
// One project's status: its applied templates in their order and every managed file's state as its badge, with what
// writes it (its templates and the project's own layer, in words), conflicted files first (getProjectStatus); from
// here its diffs, its draft when it has one, and the resolution of a conflicted file.
import type { FileStatus, Label, Resolved } from "../lib/api/types";
import PresetBadges from "../lib/draft/PresetBadges.svelte";
import { hasDraft, isLayered } from "../lib/draft/project-parts";
import WrittenBy from "../lib/draft/WrittenBy.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import StatusBadge from "../lib/ui/StatusBadge.svelte";

let { context, project, resolved }: { context: ScreenContext; project: Label; resolved?: Resolved | undefined } =
  $props();

const status = $derived(context.api.getProjectStatus(project.raw));
const draft = $derived(hasDraft(context.api, project.raw));

/** Conflicted files first, each group in the server's order. */
function conflictedFirst(files: FileStatus[]): FileStatus[] {
  const conflicted = files.filter((file) => file.state === "conflicted");
  return [...conflicted, ...files.filter((file) => file.state !== "conflicted")];
}
</script>

<section aria-labelledby="project-title">
  <PageHeader id="project-title">
    {#snippet title()}
      Project <Shown label={project} />
    {/snippet}
    {#snippet actions()}
      <Button onclick={() => context.open({ kind: "local-diff", project })}>Local diff</Button>
      <Button onclick={() => context.open({ kind: "incoming", project })}>Incoming changes</Button>
      {#await draft then shown}
        {#if shown}
          <Button onclick={() => context.open({ kind: "draft", project })}>Draft</Button>
        {/if}
      {/await}
    {/snippet}
  </PageHeader>
  {#if resolved}
    <p class="done" role="status">
      Resolved <Shown label={resolved.path} />; {resolved.conflictsLeft}
      {resolved.conflictsLeft === 1 ? "conflict" : "conflicts"}
      left.
    </p>
  {/if}
  {#await status}
    <p>Loading the status…</p>
  {:then found}
    {@const layered = isLayered(found)}
    <Card label="Applied templates">
      {#snippet header()}
        Applied templates
      {/snippet}
      {#if found.templates.length > 1}
        <p class="muted">In the order they apply: a later template's parts come after an earlier one's.</p>
      {/if}
      <ul class="applied">
        {#each found.templates as template (template.label.raw)}
          <li>
            <Shown label={template.label} wrap="anywhere" />
            <PresetBadges presets={template.presets} />
            <span class="muted">({template.source}, commit <code>{template.commit.slice(0, 12)}</code>)</span>
          </li>
        {/each}
      </ul>
    </Card>

    <h3>Managed files</h3>
    {#if found.conflictedFiles > 0}
      <p class="conflict-count" role="note">
        <strong>{found.conflictedFiles} conflicted {found.conflictedFiles === 1 ? "file" : "files"}</strong>: an update
        could not merge {found.conflictedFiles === 1 ? "it" : "them"}; resolve each before the next update.
      </p>
    {/if}
    <table class={["files", layered && "layered"]}>
      <thead>
        <tr>
          <th>File</th>
          <th>State</th>
          <th>{layered ? "Written by" : "Template"}</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each conflictedFirst(found.files) as file (file.path.raw)}
          <tr class={`state-${file.state}`}>
            <td class="path"><Shown label={file.path} wrap="anywhere" /></td>
            <td>
              <span class="state">
                <StatusBadge state={file.state} />
                {#if file.reason !== null}
                  <span class="problem">{file.reason}</span>
                {/if}
              </span>
            </td>
            <td class="template"><WrittenBy templates={file.templates} own={file.own} /></td>
            <td class="action">
              {#if file.state === "conflicted"}
                <Button
                  variant="primary"
                  aria-label={`resolve ${file.path.shown}`}
                  onclick={() => context.open({ kind: "conflict", project, file: file.path })}
                >
                  Resolve
                </Button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

<style>
.conflict-count {
  border-left: 4px solid var(--color-danger);
  background: var(--badge-danger-bg);
  color: var(--badge-danger-text);
  border-radius: var(--radius-sm);
  padding: var(--space-2) var(--space-3);
}
.files {
  width: 100%;
}
.files td {
  vertical-align: middle;
}
/* A path wraps anywhere (Shown) but keeps a few characters per line, so a narrow window does not split it letter by
 * letter. */
.files .path {
  min-width: 9ch;
}
.state {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
}
.state-conflicted {
  background: var(--badge-danger-bg);
}
.state-conflicted td {
  color: var(--badge-danger-text);
}
.action {
  text-align: right;
}

/* In a narrow window each file is a block of its own, so its Resolve stays in sight without scrolling. */
@media (max-width: 40rem) {
  .files thead {
    display: none;
  }
  .files,
  .files tbody {
    display: block;
  }
  .files tr {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2) var(--space-3);
    padding: var(--space-2);
    border-bottom: 1px solid var(--color-border);
  }
  .files td {
    border: none;
    padding: 0;
  }
  .files .path {
    flex-basis: 100%;
  }
  .files .template::before {
    content: "template ";
    color: var(--color-text-muted);
  }
  .layered .template::before {
    content: "written by ";
  }
  .files .action {
    margin-left: auto;
  }
}
</style>
