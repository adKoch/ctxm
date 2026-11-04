<script lang="ts">
// A description shown rendered (MarkdownView, ADR-018 §1), with Edit: its raw text in the editor, then Save or Cancel
// (REQ-003 §2.3). Without `save` there is no Edit, as for a template that cannot be changed. A refused save shows its
// reason and keeps the editor open with the user's text; Cancel goes back to the description as it was.
import type { Label } from "../api/types";
import ErrorBox from "../ErrorBox.svelte";
import MarkdownView from "../markdown/MarkdownView.svelte";
import Button from "../ui/Button.svelte";
import { holdUnsaved } from "../unsaved/unsaved";
import DescriptionEditor from "./DescriptionEditor.svelte";

interface Props {
  description: Label | null;
  /** What the description belongs to, as shown: names the view and the editor. */
  owner: string;
  nonce: string | undefined;
  /** Stores the text and answers the description as stored; refusals are thrown. */
  save?: (text: string) => Promise<Label>;
}

let { description, owner, nonce, save }: Props = $props();

// The description as last saved here; a new `description` from the screen takes its place.
let stored: Label | null = $derived(description);
let draft: string | null = $state(null);
let refusal: unknown = $state(null);
let saving = $state(false);
let host: HTMLDivElement;

holdUnsaved(() => draft !== null && draft !== (stored?.raw ?? ""));

function edit() {
  draft = stored?.raw ?? "";
  refusal = null;
}

function cancel() {
  draft = null;
  refusal = null;
  focusEdit();
}

async function store(text: string) {
  if (save === undefined) {
    return;
  }
  saving = true;
  try {
    stored = await save(text);
    cancel();
  } catch (error) {
    refusal = error;
  } finally {
    saving = false;
  }
}

/** Gives the focus back to Edit once the editor is gone, so a keyboard user stays where they were. */
function focusEdit() {
  queueMicrotask(() => host.querySelector<HTMLButtonElement>(".description-actions button")?.focus());
}
</script>

<div class="description" bind:this={host}>
  {#if draft === null}
    {#if stored !== null && stored.raw.trim() !== ""}
      <MarkdownView text={stored.raw} label={`description of ${owner}`} />
    {:else}
      <p class="muted">No description.</p>
    {/if}
    {#if save}
      <div class="description-actions">
        <Button onclick={edit}>Edit</Button>
      </div>
    {/if}
  {:else}
    <DescriptionEditor
      text={draft}
      {nonce}
      label={`description of ${owner}, Markdown`}
      focus
      onchange={(text) => (draft = text)}
    />
    {#if refusal !== null}
      <ErrorBox error={refusal} />
    {/if}
    <div class="description-actions">
      <Button variant="primary" disabled={saving} onclick={() => store(draft ?? "")}>Save</Button>
      <Button disabled={saving} onclick={cancel}>Cancel</Button>
    </div>
  {/if}
</div>

<style>
.description-actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
  margin-top: var(--space-3);
}
</style>
