<script lang="ts" module>
// An error response: the server's fixed word and its message, already escaped and shown as they are. `errorText` is
// the one way an error's text is shown, so a note that quotes a refusal (the template editor's check) wraps as this
// box does: a long unbroken name in the message breaks anywhere rather than running off a narrow window (DEF-005).
import { ApiError } from "./api/client";

// biome-ignore lint/style/useExportType: errorText is the markup's snippet, a value Biome cannot see; `type` would drop it.
export { errorText };

function wordOf(error: unknown): string {
  return error instanceof ApiError ? error.word : "error";
}

function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}
</script>

<script lang="ts">
let { error }: { error: unknown } = $props();
</script>

<!-- `_error`, not `error`: Biome does not see a snippet's parameter used in its markup, and no suppression reaches it. -->
{#snippet errorText(_error: unknown)}
  <strong class="word">{wordOf(_error)}</strong>
  <span class="message">{messageOf(_error)}</span>
{/snippet}

<div class="error" role="alert">
  {@render errorText(error)}
</div>

<style>
.error {
  border: 1px solid var(--color-error-border);
  border-left-width: 4px;
  color: var(--color-error-text);
  border-radius: var(--radius-sm);
  background: var(--color-error-bg);
  padding: var(--space-2) var(--space-3);
  margin: var(--space-2) 0;
}
.word {
  margin-right: var(--space-2);
}
.message {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
</style>
