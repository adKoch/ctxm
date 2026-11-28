<script lang="ts">
// What the draft is: its templates in the order they apply, the files of the project's own layer, and the library
// commit it was made at and is planned at. When the library moved since the draft was made, it says so first
// (REQ-009 §2a.2), as `ctxm draft show` does.
import type { DraftPreview } from "../api/draft-types";
import Shown from "../Shown.svelte";
import Card from "../ui/Card.svelte";
import { typedText } from "../visible";
import { OWN } from "./words";

let { draft }: { draft: DraftPreview } = $props();

/** `draft.toml`'s commit is text from outside, not checked as hex: its hidden characters show as `\u{X}`. */
function shortCommit(commit: string): string {
  return typedText(Array.from(commit).slice(0, 12).join(""));
}

/** What follows a followed template's name in the note: a comma, or the sentence's full stop after the last. */
function punctuationAfter(index: number): string {
  return index === draft.changedTemplates.length - 1 ? "." : ",";
}
</script>

{#if draft.libraryChanged}
  <p class="library-changed" role="status">
    <strong>The library changed since the draft was made</strong>
    (at commit
    <code>{shortCommit(draft.draftCommit)}</code>): planned at commit <code>{draft.commit.slice(0, 12)}</code>.
    <!-- The contract makes the flag true exactly when this list is not empty. -->
    Templates that follow the library:
    {#each draft.changedTemplates as template, index (template.raw)}
      <Shown label={template} wrap="anywhere" />{punctuationAfter(index)}
    {/each}
  </p>
{/if}
<Card label="the draft">
  {#snippet header()}
    The draft
  {/snippet}
  <dl class="setup">
    <dt>Templates, in the order they apply</dt>
    <dd>
      {#if draft.templates.length === 0}
        <span class="muted">none</span>
      {:else}
        <ol class="templates">
          {#each draft.templates as template (template.raw)}
            <li><Shown label={template} wrap="anywhere" /></li>
          {/each}
        </ol>
      {/if}
    </dd>
    <dt>Files of {OWN}</dt>
    <dd>
      {#if draft.own.length === 0}
        <span class="muted">none</span>
      {:else}
        <ul class="own">
          {#each draft.own as target (target.raw)}
            <li><Shown label={target} wrap="anywhere" /></li>
          {/each}
        </ul>
      {/if}
    </dd>
    {#if !draft.libraryChanged}
      <dt>Library commit</dt>
      <dd><code>{draft.commit.slice(0, 12)}</code></dd>
    {/if}
  </dl>
</Card>

<style>
.library-changed {
  border-left: 4px solid var(--color-warning-border);
  background: var(--badge-warning-bg);
  color: var(--badge-warning-text);
  border-radius: var(--radius-sm);
  padding: var(--space-2) var(--space-3);
}
.setup {
  margin: 0;
}
.setup dt {
  font-weight: 600;
}
.setup dd {
  margin: 0 0 var(--space-2);
}
.templates,
.own {
  margin: 0;
  padding-left: var(--space-5);
}
</style>
