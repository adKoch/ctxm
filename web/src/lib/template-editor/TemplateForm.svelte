<script lang="ts">
// The template editor's form (REQ-004 §2.1–2.3, §3.2): the name of a new template, the description, the variables,
// the files and the links kept as they are; checked while it is written, so code marks show before the save; Save
// stores it as one library commit and opens the template. A refused save shows its reason and keeps everything typed;
// a refused variable is found here and nothing is sent.
import { onDestroy } from "svelte";
import { ApiError } from "../api/client";
import type { Authored, Label } from "../api/types";
import ErrorBox from "../ErrorBox.svelte";
import type { ScreenContext } from "../navigation";
import Shown from "../Shown.svelte";
import Button from "../ui/Button.svelte";
import Card from "../ui/Card.svelte";
import { holdUnsaved } from "../unsaved/unsaved";
import ContentField from "./ContentField.svelte";
import { type Draft, newFile, requestOf, sentTextOf } from "./draft";
import { type CheckOutcome, DraftCheck } from "./draft-check";
import FileEntry from "./FileEntry.svelte";
import VariablesCard from "./VariablesCard.svelte";
import { firstProblem } from "./variables";

interface Props {
  draft: Draft;
  /** The template edited; none for a new one. */
  editing: Label | null;
  context: ScreenContext;
}

let { draft = $bindable(), editing, context }: Props = $props();

let refusal: unknown = $state(null);
let checkRefusal: unknown = $state(null);
let saving = $state(false);
/** The template as read, as a save would send it: a draft that sends anything else is unsaved. */
const asRead = sentTextOf($state.snapshot(draft));
holdUnsaved(() => sentTextOf(draft) !== asRead);

const check = new DraftCheck({
  check: (request) => context.api.checkTemplate(editing === null ? "new" : "edit", request),
  found: showCheck,
});

$effect(() => {
  const request = requestOf(draft);
  if (request.name.trim() === "") {
    check.stop();
    checkRefusal = null;
    return;
  }
  check.schedule(
    $state.snapshot(request),
    draft.entries.map((entry) => entry.id),
  );
});

onDestroy(() => check.stop());

function showCheck(outcome: CheckOutcome) {
  if (outcome.kind === "refused") {
    checkRefusal = outcome.error;
    return;
  }
  checkRefusal = null;
  for (const entry of draft.entries) {
    if (entry.kind === "file") {
      entry.marks = outcome.marks.get(entry.id) ?? [];
    }
  }
}

function wordOf(error: unknown): string {
  return error instanceof ApiError ? error.word : "error";
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function addFile() {
  draft.entries.push(newFile());
}

function removeEntry(id: number) {
  draft.entries = draft.entries.filter((entry) => entry.id !== id);
}

async function save() {
  refusal = refusedVariables();
  if (refusal !== null) {
    return;
  }
  saving = true;
  try {
    opened(await store());
  } catch (error) {
    refusal = error;
  } finally {
    saving = false;
  }
}

/** A variable the save would refuse, found here so nothing is sent. */
function refusedVariables(): ApiError | null {
  const problem = firstProblem(draft.variables);
  return problem === null ? null : new ApiError(400, "invalid-variable", problem);
}

function store(): Promise<Authored> {
  const request = requestOf(draft);
  return editing === null ? context.api.createTemplate(request) : context.api.saveTemplate(request);
}

function opened(stored: Authored) {
  check.stop();
  context.replace({ kind: "template", name: stored.template });
}
</script>

<form onsubmit={(event) => event.preventDefault()}>
  {#if editing === null}
    <Card label="name">
      <label class="name">
        New template's name
        <input name="name" bind:value={draft.name} autocomplete="off" spellcheck="false">
      </label>
    </Card>
  {/if}
  <Card label="description">
    {#snippet header()}
      <h3>Description (optional)</h3>
    {/snippet}
    <ContentField
      text={draft.description}
      onchange={(text) => (draft.description = text)}
      target="description.md"
      label="the description"
      nonce={context.nonce}
    />
  </Card>
  <VariablesCard bind:variables={draft.variables} />

  <h3>Files and links, in the order they apply</h3>
  {#if draft.entries.length === 0}
    <p class="muted">No files yet.</p>
  {/if}
  {#each draft.entries as entry, index (entry.id)}
    {#if entry.kind === "file"}
      <FileEntry
        file={entry}
        change={(changed) => Object.assign(entry, changed)}
        number={index + 1}
        nonce={context.nonce}
        remove={() => removeEntry(entry.id)}
      />
    {:else}
      <Card label={`link ${index + 1}`}>
        <p class="link">
          Links the template <Shown label={entry.template} wrap="anywhere" />, kept as it is.
          <Button aria-label={`remove link ${index + 1}`} onclick={() => removeEntry(entry.id)}>Remove</Button>
        </p>
      </Card>
    {/if}
  {/each}
  <p><Button onclick={addFile}>Add a file</Button></p>

  {#if checkRefusal !== null}
    <p class="muted" role="status">
      Saving now would be refused: <strong>{wordOf(checkRefusal)}</strong>
      <span class="message">{messageOf(checkRefusal)}</span>
    </p>
  {/if}
  {#if refusal !== null}
    <ErrorBox error={refusal} />
  {/if}
  <p><Button variant="primary" disabled={saving} onclick={save}>Save</Button></p>
</form>

<style>
h3 {
  margin: 0;
}
.name {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
}
.name input {
  max-width: 100%;
  box-sizing: border-box;
}
.link {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  margin: 0;
}
</style>
