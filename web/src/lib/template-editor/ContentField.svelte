<script lang="ts">
// A file's content while it is written: the shared editor (the text's own line endings, Tab leaves it), and for a
// Markdown file a Write / Preview switch over its rendered Preview (ADR-018 §1). The text lives in the draft, so it
// outlasts the switch; every edit goes to it through `onchange`.
import DescriptionEditor from "../description/DescriptionEditor.svelte";
import MarkdownView from "../markdown/MarkdownView.svelte";
import { isMarkdownPath } from "../markdown/render";
import Button from "../ui/Button.svelte";

interface Props {
  text: string;
  onchange: (text: string) => void;
  /** Where the file lands: a Markdown target gets the Preview. */
  target: string;
  /** Names the file for assistive technology ("file 2"). */
  label: string;
  nonce: string | undefined;
}

let { text, onchange, target, label, nonce }: Props = $props();

const MODES = [
  { mode: "write", word: "Write" },
  { mode: "preview", word: "Preview" },
] as const;

let shown: "write" | "preview" = $state("write");
const markdown = $derived(isMarkdownPath(target));
</script>

{#if markdown}
  <div class="switch" role="group" aria-label={`Show ${label} as`}>
    {#each MODES as { mode, word } (mode)}
      <Button
        variant={shown === mode ? "primary" : "secondary"}
        aria-pressed={shown === mode}
        onclick={() => (shown = mode)}
        >{word}</Button
      >
    {/each}
  </div>
{/if}
{#if markdown && shown === "preview"}
  {#if text.trim() === ""}
    <p class="muted">No content.</p>
  {:else}
    <MarkdownView {text} label={`preview of ${label}`} />
  {/if}
{:else}
  <DescriptionEditor {text} {nonce} label={`content of ${label}`} {onchange} />
{/if}

<style>
.switch {
  display: flex;
  gap: var(--space-2);
  margin-bottom: var(--space-3);
}
</style>
