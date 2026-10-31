<script lang="ts">
// One project's status: its applied templates and every managed file's state as its badge, conflicted files first
// (getProjectStatus); from here its diffs and the resolution of a conflicted file.
import type { FileStatus, Label, Resolved } from "../lib/api/types";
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
    <Card label="Applied templates">
      {#snippet header()}
        Applied templates
      {/snippet}
      <ul class="applied">
        {#each found.templates as template (template.name.raw)}
          <li>
            <Shown label={template.name} />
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
    <table class="files">
      <thead>
        <tr>
          <th>File</th>
          <th>State</th>
          <th>Template</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each conflictedFirst(found.files) as file (file.path.raw)}
          <tr class={`state-${file.state}`}>
            <td class="path"><Shown label={file.path} /></td>
            <td>
              <span class="state">
                <StatusBadge state={file.state} />
                {#if file.reason !== null}
                  <span class="problem">{file.reason}</span>
                {/if}
              </span>
            </td>
            <td class="template"><Shown label={file.template} /></td>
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
/* A long path wraps anywhere, every space kept, instead of widening the page (the h2 is PageHeader's). In the
 * table a path keeps a few characters per line, so a narrow window does not split it letter by letter. */
section :global(h2 .shown),
.files .path :global(.shown) {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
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
  .files .action {
    margin-left: auto;
  }
}
</style>
