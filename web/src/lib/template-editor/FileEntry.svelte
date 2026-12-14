<script lang="ts">
// One file of the template being written: where it lands (target), its path in the template's folder, merge type,
// `render`, and its content; marked when it can run code (ADR-008), from the latest check of the draft. A file whose
// content cannot be written here keeps it, and says why. Every change goes to the draft through `change`.
import CodeMarks from "../CodeMarks.svelte";
import { setMarkdownHeading } from "../markdown/headings";
import Shown from "../Shown.svelte";
import Button from "../ui/Button.svelte";
import Card from "../ui/Card.svelte";
import ContentField from "./ContentField.svelte";
import { type DraftFile, type FileChange, hasTemplateExpression, MERGE_TYPES, mergeTypeOf } from "./draft";

interface Props {
  file: DraftFile;
  /** Its place in the template, counted from 1: names the file and its fields. */
  number: number;
  nonce: string | undefined;
  change: (changed: FileChange) => void;
  remove: () => void;
}

let { file, number, nonce, change, remove }: Props = $props();

// A Preview's `#` sits under the file's `h4`.
setMarkdownHeading(5);

const name = $derived(`file ${number}`);
</script>

<Card label={name}>
  {#snippet header()}
    <h4>File {number}</h4>
    {#if file.stored}
      <Shown label={file.stored.fragment} wrap="anywhere" />
    {/if}
    <CodeMarks marks={file.marks} />
    <Button aria-label={`remove ${name}`} onclick={remove}>Remove</Button>
  {/snippet}
  <div class="fields">
    <label>
      Target in the project
      <input
        value={file.target}
        oninput={(event) => change({ target: event.currentTarget.value })}
        autocomplete="off"
        spellcheck="false"
        aria-label={`target of ${name}`}
      >
    </label>
    {#if file.kept === null}
      <label>
        Path in the template's folder
        <input
          value={file.path}
          oninput={(event) => change({ path: event.currentTarget.value })}
          placeholder={hasTemplateExpression(file.target) ? "required for a template target" : "the target's path"}
          autocomplete="off"
          spellcheck="false"
          aria-label={`path of ${name}`}
        >
      </label>
    {/if}
    <label>
      Merge type
      <select
        value={file.mergeType ?? ""}
        onchange={(event) => change({ mergeType: mergeTypeOf(event.currentTarget.value) })}
        aria-label={`merge type of ${name}`}
      >
        <option value="">default for the target</option>
        {#each MERGE_TYPES as mergeType (mergeType)}
          <option value={mergeType}>{mergeType}</option>
        {/each}
      </select>
    </label>
    <label class="render">
      <input
        type="checkbox"
        checked={file.render}
        onchange={(event) => change({ render: event.currentTarget.checked })}
        aria-label={`render ${name}`}
      >
      Render (fill in the template's variables)
    </label>
  </div>
  {#if file.kept === "withheld"}
    <p class="muted">
      Its content is withheld (on the denylist) and stays as it is; change it with the ctxm command line.
    </p>
  {:else if file.kept === "binary"}
    <p class="muted">Its content is not text and stays as it is.</p>
  {:else if file.kept === "directory"}
    <p class="muted">A directory fragment: its files stay as they are.</p>
  {:else}
    {#if file.stored?.path === ""}
      <p class="muted">
        Kept outside this template's folder: changed content is written into the folder, at the path above (or the
        target's), and the original stays where it is.
      </p>
    {/if}
    <ContentField text={file.text} target={file.target} label={name} {nonce} onchange={(text) => change({ text })} />
  {/if}
</Card>

<style>
h4 {
  margin: 0;
}
.fields {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 16rem), 1fr));
  gap: var(--space-2) var(--space-4);
  margin-bottom: var(--space-3);
}
.fields label {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  min-width: 0;
}
.fields .render {
  flex-direction: row;
  align-items: center;
}
input:not([type="checkbox"]),
select {
  min-width: 0;
  width: 100%;
  box-sizing: border-box;
}
</style>
