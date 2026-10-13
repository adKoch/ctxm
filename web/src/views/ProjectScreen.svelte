<script lang="ts">
// One project's status: its applied templates and every managed file's state in the contract's words, conflicted
// files first in the eye (getProjectStatus); from here its diffs and the resolution of a conflicted file.
import type { Label, Resolved } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";

let { context, project, resolved }: { context: ScreenContext; project: Label; resolved?: Resolved | undefined } =
  $props();

const status = $derived(context.api.getProjectStatus(project.raw));
</script>

<section aria-labelledby="project-title">
  <h2 id="project-title">Project <Shown label={project} /></h2>
  {#if resolved}
    <p class="done" role="status">
      Resolved <Shown label={resolved.path} />; {resolved.conflictsLeft}
      {resolved.conflictsLeft === 1 ? "conflict" : "conflicts"}
      left.
    </p>
  {/if}
  <p>
    <button type="button" onclick={() => context.open({ kind: "local-diff", project })}>Local diff</button>
    <button type="button" onclick={() => context.open({ kind: "incoming", project })}>Incoming changes</button>
  </p>
  {#await status}
    <p>Loading the status…</p>
  {:then found}
    <h3>Applied templates</h3>
    <ul class="applied">
      {#each found.templates as template (template.name.raw)}
        <li>
          <Shown label={template.name} />
          <span class="muted">({template.source}, commit <code>{template.commit.slice(0, 12)}</code>)</span>
        </li>
      {/each}
    </ul>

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
        {#each found.files as file (file.path.raw)}
          <tr class={`state-${file.state}`}>
            <td><Shown label={file.path} /></td>
            <td class="state">
              {#if file.state === "conflicted"}
                <strong>conflicted</strong>
              {:else}
                {file.state}
              {/if}
              {#if file.reason !== null}
                <span class="problem">{file.reason}</span>
              {/if}
            </td>
            <td><Shown label={file.template} /></td>
            <td>
              {#if file.state === "conflicted"}
                <button
                  type="button"
                  aria-label={`resolve ${file.path.shown}`}
                  onclick={() => context.open({ kind: "conflict", project, file: file.path })}
                >
                  Resolve
                </button>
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
