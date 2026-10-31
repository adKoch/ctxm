<script lang="ts">
// The review of a resolution, as the CLI's review shows what it writes: the change, `EXECUTABLE`, every code-running
// mark, how many changes can run code, and the diff. Confirming is offered only for a review the server has not
// refused since; after a refusal the user reviews again.
import type { ResolutionReview } from "./api/types";
import CodeMarks from "./CodeMarks.svelte";
import DiffLines from "./DiffLines.svelte";
import ErrorBox from "./ErrorBox.svelte";
import Shown from "./Shown.svelte";
import Badge from "./ui/Badge.svelte";
import Button from "./ui/Button.svelte";
import Card from "./ui/Card.svelte";

interface Props {
  review: ResolutionReview;
  /** The refusal of the last confirmation or review, if any. */
  failure: unknown;
  /** The confirmation was refused: the review must be made again. */
  stale: boolean;
  busy: boolean;
  onconfirm: () => void;
  onreviewagain: () => void;
  onback: () => void;
}

let { review, failure, stale, busy, onconfirm, onreviewagain, onback }: Props = $props();
</script>

<div class="review">
  <Card>
    {#snippet header()}
      <h3>Review</h3>
    {/snippet}
    <p class="what">
      <span class="change"><Badge tone="info">{review.change}</Badge></span>
      <Shown label={review.path} />
      {#if review.executable}
        <strong class="mark">EXECUTABLE</strong>
      {/if}
      <CodeMarks marks={review.marks} />
    </p>
    <p class={review.codeRunningChanges > 0 ? "code-running mark" : "code-running"}>
      {review.codeRunningChanges}
      {review.codeRunningChanges === 1 ? "change" : "changes"}
      can run code. {review.conflictsLeft}
      {review.conflictsLeft === 1 ? "conflict" : "conflicts"}
      left after this one.
    </p>
    {#if review.change === "unchanged"}
      <p>The file is not written; only ctxm's record of the conflict changes.</p>
    {:else}
      <DiffLines lines={review.lines} label={`resolution of ${review.path.shown}`} />
    {/if}
    {#if failure !== undefined}
      <ErrorBox error={failure} />
      <p class="muted">Nothing was written. Review the resolution again before confirming.</p>
    {/if}
    <p class="actions">
      {#if stale}
        <Button variant="primary" onclick={onreviewagain} disabled={busy}>Review again</Button>
      {:else}
        <Button variant="primary" onclick={onconfirm} disabled={busy}>Confirm and resolve</Button>
      {/if}
      <Button onclick={onback} disabled={busy}>Back to editing</Button>
    </p>
  </Card>
</div>

<style>
h3 {
  margin: 0;
  font-size: var(--text-lg);
}
.what :global(.shown) {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}
</style>
