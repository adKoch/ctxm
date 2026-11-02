<script lang="ts">
// The template editor (REQ-004 §2.1–2.3, ADR-019): a new template written from scratch, read at the library's commit
// (getLibrary), or a local one as getTemplateForEditing reads it, with each file's content and code marks.
import { onMount } from "svelte";
import type { Label } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import { setMarkdownHeading } from "../lib/markdown/headings";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import { type Draft, draftOf, emptyDraft } from "../lib/template-editor/draft";
import TemplateForm from "../lib/template-editor/TemplateForm.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";

/** `name`: the template edited; none for a new one. */
let { context, name }: { context: ScreenContext; name: Label | null } = $props();

// The description's Preview sits under its card's `h3`; a file's sets its own (FileEntry).
setMarkdownHeading(4);

let draft: Draft | null = $state(null);
let failure: unknown = $state(null);

onMount(() => {
  read().then(
    (read) => (draft = read),
    (error: unknown) => (failure = error),
  );
});

async function read(): Promise<Draft> {
  if (name === null) {
    return emptyDraft((await context.api.getLibrary()).commit);
  }
  return draftOf(await context.api.getTemplateForEditing(name.raw));
}
</script>

<section aria-labelledby="editor-title">
  <PageHeader id="editor-title">
    {#snippet title()}
      {#if name === null}
        New template
      {:else}
        Edit template <Shown label={name} />
      {/if}
    {/snippet}
  </PageHeader>
  {#if failure !== null}
    <ErrorBox error={failure} />
  {:else if draft === null}
    <p>Loading…</p>
  {:else}
    <TemplateForm bind:draft editing={name} {context} />
  {/if}
</section>
