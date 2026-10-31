<script lang="ts">
// What an update would bring, read-only (getIncoming): the review `ctxm update --dry-run` prints, with every
// code-running mark, and the diff `ctxm diff --incoming` prints. Updating stays with the CLI in 0.1; the screen names
// the command that applies exactly this plan.
import type { Label } from "../lib/api/types";
import CodeMarks from "../lib/CodeMarks.svelte";
import DiffLines from "../lib/DiffLines.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Badge from "../lib/ui/Badge.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import WithheldNote from "../lib/WithheldNote.svelte";

let { context, project }: { context: ScreenContext; project: Label } = $props();

const incoming = $derived(context.api.getIncoming(project.raw));
</script>

<section aria-labelledby="incoming-title">
  <PageHeader id="incoming-title">
    {#snippet title()}
      Incoming changes for <Shown label={project} />
    {/snippet}
    {#snippet subtitle()}
      What an update from the library would write; nothing is written here.
    {/snippet}
  </PageHeader>
  {#await incoming}
    <p>Loading what an update would bring…</p>
  {:then found}
    <p>
      Template <Shown label={found.template} /> ({found.source}): commit <code>{found.fromCommit.slice(0, 12)}</code>
      → <code>{found.toCommit.slice(0, 12)}</code>
    </p>
    {#if found.upToDate}
      <p class="up-to-date" role="status">Up to date: the library has nothing new for this project.</p>
    {/if}
    {#if found.files.length > 0}
      <Card label="files of the update">
        <div class="scroll">
          <table class="reviewed">
            <thead>
              <tr>
                <th>Change</th>
                <th>File</th>
                <th>Merge type</th>
                <th>Notes</th>
              </tr>
            </thead>
            <tbody>
              {#each found.files as file (file.path.raw)}
                <tr class={file.marks.length > 0 ? "runs-code" : ""}>
                  <td class="change">{file.change}</td>
                  <td class="path"><Shown label={file.path} /></td>
                  <td class="merge-type">{file.mergeType}</td>
                  <td class="notes">
                    {#if file.executable}
                      <strong class="mark">EXECUTABLE</strong>
                    {/if}
                    {#if file.conflicted}
                      <span class="conflict"><Badge tone="danger">CONFLICT</Badge></span>
                    {/if}
                    <CodeMarks marks={file.marks} />
                    {#each file.warnings as warning (warning)}
                      <span class="warning"><Badge tone="warning">warning: {warning}</Badge></span>
                    {/each}
                    {#if file.withheld}
                      <span class="withheld-tag"><Badge tone="neutral">content withheld</Badge></span>
                    {/if}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </Card>
    {/if}
    <p class={found.codeRunningChanges > 0 ? "code-running mark" : "code-running"}>
      {found.codeRunningChanges}
      {found.codeRunningChanges === 1 ? "change" : "changes"}
      can run code; {found.conflictedFiles}
      {found.conflictedFiles === 1 ? "file" : "files"}
      would be left conflicted.
    </p>
    {#if found.files.some((file) => file.withheld)}
      <WithheldNote command="ctxm diff --incoming" />
    {/if}
    {#if found.lines.length > 0}
      <h3>Diff</h3>
      <DiffLines lines={found.lines} label="incoming diff" />
    {/if}
    {#if !found.upToDate}
      <Card label="apply in the CLI">
        <p class="cli-only">
          The web UI does not update projects. To apply exactly this plan, run in the project's folder:
          <code class="command">ctxm update --yes {found.planId}</code>
        </p>
      </Card>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

<style>
/* A long path wraps anywhere, every space kept, instead of widening the page (the h2 is PageHeader's). */
section :global(h2 .shown) {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.scroll {
  overflow-x: auto;
}
/* Words break only where they must: the card's `anywhere` would let a narrow window split every word. */
.reviewed {
  border-collapse: collapse;
  width: 100%;
  margin: 0;
  overflow-wrap: normal;
}
.reviewed th,
.reviewed td {
  border-bottom: 1px solid var(--color-border);
  padding: var(--space-1) var(--space-2);
  text-align: left;
  vertical-align: top;
}
.reviewed tbody tr:last-child td {
  border-bottom: none;
}
.runs-code td:first-child {
  box-shadow: inset 4px 0 var(--color-danger);
}
.path :global(.shown) {
  white-space: pre-wrap;
  overflow-wrap: break-word;
}
.notes > * {
  margin-right: var(--space-1);
}
.command {
  overflow-wrap: anywhere;
}

/* In a narrow window each file is a block of its own, so its notes (the code-running marks) stay in sight. */
@media (max-width: 40rem) {
  .reviewed thead {
    display: none;
  }
  .reviewed,
  .reviewed tbody {
    display: block;
  }
  .reviewed tr {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-3);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--color-border);
  }
  .reviewed tbody tr:last-child {
    border-bottom: none;
  }
  .reviewed td {
    border: none;
    padding: 0;
  }
  .runs-code {
    box-shadow: inset 4px 0 var(--color-danger);
    padding-left: var(--space-3);
  }
  .runs-code td:first-child {
    box-shadow: none;
  }
  .merge-type::before {
    content: "merge type ";
    color: var(--color-text-muted);
  }
  .notes {
    flex-basis: 100%;
  }
}
</style>
