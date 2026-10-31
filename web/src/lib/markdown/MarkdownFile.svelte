<script lang="ts">
// A whole Markdown file, read-only, with a switch between its original text (CodeView, as every file shows) and its
// rendered preview (REQ-003 §2.1). It opens on the original.
import CodeView from "../CodeView.svelte";
import Button from "../ui/Button.svelte";
import MarkdownView from "./MarkdownView.svelte";

let { text, nonce, name }: { text: string; nonce: string | undefined; name: string } = $props();

const MODES = [
  { mode: "original", word: "Original" },
  { mode: "preview", word: "Preview" },
] as const;

let shown: "original" | "preview" = $state("original");
</script>

<div class="switch" role="group" aria-label="Show the file as">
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
  <MarkdownView {text} label={`preview of ${name}`} />
{:else}
  <CodeView {text} {nonce} label={`content of ${name}`} />
{/if}

<style>
.switch {
  display: flex;
  gap: var(--space-2);
  margin-bottom: var(--space-3);
}
</style>
