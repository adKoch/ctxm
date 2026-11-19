<script lang="ts">
// Every file applying the draft would write, in the draft's order, then those no part of it writes any more: the
// change, the review's notes (code-running marks first, ADR-008), "kept as it is; no longer managed" for a file the
// draft leaves behind, and *Show* to open the file's lines and difference.
import type { PreviewedFile } from "../api/draft-types";
import Shown from "../Shown.svelte";
import Badge from "../ui/Badge.svelte";
import Button from "../ui/Button.svelte";
import Card from "../ui/Card.svelte";
import ReviewNotes from "./ReviewNotes.svelte";
import { isLeftBehind, NO_LONGER_MANAGED } from "./words";

let { files, opened, open }: { files: PreviewedFile[]; opened: string | null; open: (path: string) => void } = $props();
</script>

<Card label="files of the draft">
  <div class="scroll">
    <table class="drafted">
      <thead>
        <tr>
          <th>Change</th>
          <th>File</th>
          <th>Notes</th>
          <th></th>
        </tr>
      </thead>
      <tbody>
        {#each files as file (file.path.raw)}
          <tr class={file.marks.length > 0 ? "runs-code" : ""}>
            <td class="change">{file.change}</td>
            <td class="path"><Shown label={file.path} wrap="words" /></td>
            <td class="notes">
              <ReviewNotes {file}>
                {#if isLeftBehind(file)}
                  <span class="unmanaged"><Badge tone="warning">{NO_LONGER_MANAGED}</Badge></span>
                {/if}
              </ReviewNotes>
            </td>
            <td class="action">
              <Button
                variant={opened === file.path.raw ? "primary" : "secondary"}
                aria-label={`show ${file.path.shown}`}
                aria-pressed={opened === file.path.raw}
                onclick={() => open(file.path.raw)}
              >
                Show
              </Button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</Card>

<style>
.scroll {
  overflow-x: auto;
}
/* Words break only where they must, as in the incoming review. */
.drafted {
  border-collapse: collapse;
  width: 100%;
  margin: 0;
  overflow-wrap: normal;
}
.drafted th,
.drafted td {
  border-bottom: 1px solid var(--color-border);
  padding: var(--space-1) var(--space-2);
  text-align: left;
  vertical-align: top;
}
.drafted tbody tr:last-child td {
  border-bottom: none;
}
.runs-code td:first-child {
  box-shadow: inset 4px 0 var(--color-danger);
}
.action {
  text-align: right;
}

/* In a narrow window each file is a block of its own, so its notes and Show stay in sight. */
@media (max-width: 40rem) {
  .drafted thead {
    display: none;
  }
  .drafted,
  .drafted tbody {
    display: block;
  }
  .drafted tr {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-3);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--color-border);
  }
  .drafted tbody tr:last-child {
    border-bottom: none;
  }
  .drafted td {
    border: none;
    padding: 0;
  }
  .runs-code {
    box-shadow: inset 4px 0 var(--color-danger);
    padding-left: var(--space-3);
  }
  .runs-code td:first-child {
    box-shadow: none;
  }
  .notes {
    flex-basis: 100%;
  }
  .action {
    margin-left: auto;
  }
}
</style>
