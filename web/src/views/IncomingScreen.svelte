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
import WithheldNote from "../lib/WithheldNote.svelte";

let { context, project }: { context: ScreenContext; project: Label } = $props();

const incoming = $derived(context.api.getIncoming(project.raw));
</script>

<section aria-labelledby="incoming-title">
  <h2 id="incoming-title">Incoming changes for <Shown label={project} /></h2>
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
              <td><Shown label={file.path} /></td>
              <td>{file.mergeType}</td>
              <td class="notes">
                {#if file.executable}
                  <strong class="mark">EXECUTABLE</strong>
                {/if}
                {#if file.conflicted}
                  <strong class="conflict">CONFLICT</strong>
                {/if}
                <CodeMarks marks={file.marks} />
                {#each file.warnings as warning (warning)}
                  <span class="warning">warning: {warning}</span>
                {/each}
                {#if file.withheld}
                  <span class="withheld-tag">content withheld</span>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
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
      <p class="cli-only">
        The web UI does not update projects. To apply exactly this plan, run in the project's folder:
        <code class="command">ctxm update --yes {found.planId}</code>
      </p>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>
