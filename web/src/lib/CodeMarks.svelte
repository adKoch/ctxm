<script lang="ts">
// A file's code-running marks (ADR-008), shown prominently as the CLI's review shows them: `!! CAN RUN CODE:` and the
// contract's words. Nothing when the file has none.
import type { Mark } from "./api/types";

let { marks }: { marks: Mark[] } = $props();
</script>

{#if marks.length > 0}
  <strong class="code-marks" role="note">!! CAN RUN CODE: {marks.join(", ")}</strong>
{/if}

<style>
.code-marks {
  display: inline-block;
  color: var(--color-on-danger);
  background: var(--color-danger);
  padding: 0 var(--space-2);
  border-radius: var(--radius-sm);
  margin: 0 var(--space-1);
}
</style>
