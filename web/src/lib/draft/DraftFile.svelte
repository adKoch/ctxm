<script lang="ts">
// One file of a draft's preview, opened: its lines marked by where each comes from, then its difference to the file
// on disk. A withheld file shows neither (the denylist), an absent one says so, and non-UTF-8 content is not shown.
import type { PreviewedFile } from "../api/draft-types";
import DiffLines from "../DiffLines.svelte";
import Shown from "../Shown.svelte";
import Card from "../ui/Card.svelte";
import WithheldNote from "../WithheldNote.svelte";
import MarkedLines from "./MarkedLines.svelte";
import { isLeftBehind, markedLines, NO_LONGER_MANAGED } from "./words";

let { file }: { file: PreviewedFile } = $props();

const lines = $derived(markedLines(file.content, file.lineSources));
</script>

<Card label={`draft file ${file.path.shown}`}>
  {#snippet header()}
    <Shown label={file.path} wrap="anywhere" />
  {/snippet}
  {#if isLeftBehind(file)}
    <p class="left-behind" role="note">{NO_LONGER_MANAGED}: ctxm leaves the file on disk as it is.</p>
  {/if}
  {#if file.withheld}
    <WithheldNote command="ctxm draft show" />
  {:else if file.content === null}
    <p class="muted">Absent after applying the draft.</p>
  {:else if file.content.encoding !== "utf-8"}
    <p class="muted">The file is not UTF-8 text; see its lines with <code>ctxm draft show</code>.</p>
  {:else}
    <h4>Lines and where they come from</h4>
    <MarkedLines {lines} label={`lines of ${file.path.shown}`} />
  {/if}
  {#if !file.withheld}
    <h4>Difference to the file on disk</h4>
    {#if file.diff.length > 0}
      <DiffLines lines={file.diff} label={`diff of ${file.path.shown}`} />
    {:else}
      <p class="muted no-difference">No difference: the file on disk stays as it is.</p>
    {/if}
  {/if}
</Card>

<style>
.left-behind {
  border-left: 4px solid var(--color-warning-border);
  background: var(--badge-warning-bg);
  color: var(--badge-warning-text);
  border-radius: var(--radius-sm);
  padding: var(--space-2) var(--space-3);
}
</style>
