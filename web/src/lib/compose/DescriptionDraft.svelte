<script lang="ts">
// The new template's description while composing (REQ-003 §2.3): Markdown written in the editor, with a switch to its
// rendered Preview. The text lives in the screen (`text`), so it outlasts the switch and the review.
import DescriptionEditor from "../description/DescriptionEditor.svelte";
import MarkdownView from "../markdown/MarkdownView.svelte";
import Button from "../ui/Button.svelte";

let { text = $bindable(), nonce }: { text: string; nonce: string | undefined } = $props();

const MODES = [
  { mode: "write", word: "Write" },
  { mode: "preview", word: "Preview" },
] as const;

let shown: "write" | "preview" = $state("write");
</script>

<div class="switch" role="group" aria-label="Show the description as">
  {#each MODES as { mode, word } (mode)}
    <Button
      variant={shown === mode ? "primary" : "secondary"}
      aria-pressed={shown === mode}
      onclick={() => (shown = mode)}
      >{word}</Button
    >
  {/each}
</div>
{#if shown === "preview"}
  {#if text.trim() === ""}
    <p class="muted">No description.</p>
  {:else}
    <MarkdownView {text} label="preview of the new template's description" />
  {/if}
{:else}
  <DescriptionEditor
    {text}
    {nonce}
    label="the new template's description, Markdown"
    onchange={(changed) => (text = changed)}
  />
{/if}

<style>
.switch {
  display: flex;
  gap: var(--space-2);
  margin-bottom: var(--space-3);
}
</style>
