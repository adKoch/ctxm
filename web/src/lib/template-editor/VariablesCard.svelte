<script lang="ts">
// The template's variables and their defaults (REQ-004 §3.2), which a file with Render fills in: added, changed and
// removed here, sent with the whole template. A name the save would refuse says why under its field. The default is
// a text area, so a stored value with a line break keeps it.
import Button from "../ui/Button.svelte";
import Card from "../ui/Card.svelte";
import { type DraftVariable, draftVariable, problemOf } from "./variables";

let { variables = $bindable() }: { variables: DraftVariable[] } = $props();

function add() {
  variables.push(draftVariable());
}

function remove(id: number) {
  variables = variables.filter((variable) => variable.id !== id);
}
</script>

<Card label="variables">
  {#snippet header()}
    <h3>Variables (defaults a rendered file fills in)</h3>
  {/snippet}
  {#if variables.length === 0}
    <p class="muted">No variables.</p>
  {/if}
  {#each variables as variable, index (variable.id)}
    {@const row = `variable ${index + 1}`}
    {@const problem = problemOf(variable, variables)}
    <div class="variable">
      <label>
        Name
        <input
          bind:value={variable.name}
          autocomplete="off"
          spellcheck="false"
          aria-label={`name of ${row}`}
          aria-invalid={problem !== null}
          aria-describedby={problem === null ? undefined : `problem-${variable.id}`}
        >
      </label>
      <label>
        Default
        <textarea bind:value={variable.value} rows="1" spellcheck="false" aria-label={`default of ${row}`}></textarea>
      </label>
      <Button aria-label={`remove ${row}`} onclick={() => remove(variable.id)}>Remove</Button>
      {#if problem !== null}
        <p class="problem" id={`problem-${variable.id}`}>{problem}</p>
      {/if}
    </div>
  {/each}
  <p><Button onclick={add}>Add a variable</Button></p>
</Card>

<style>
h3 {
  margin: 0;
}
.variable {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-end;
  gap: var(--space-2) var(--space-4);
  margin-bottom: var(--space-3);
}
.variable + .variable {
  border-top: 1px solid var(--color-border);
  padding-top: var(--space-3);
}
.variable label {
  display: flex;
  flex-direction: column;
  gap: var(--space-1);
  min-width: 0;
  flex: 1 1 12rem;
}
input,
textarea {
  min-width: 0;
  width: 100%;
  box-sizing: border-box;
  font: inherit;
}
textarea {
  resize: vertical;
}
.problem {
  flex-basis: 100%;
  margin: 0;
  color: var(--color-error-text);
}
</style>
