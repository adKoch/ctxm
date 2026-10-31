<script lang="ts">
// An error response: the server's fixed word and its message, already escaped and shown as they are.
import { ApiError } from "./api/client";

let { error }: { error: unknown } = $props();

const word = $derived(error instanceof ApiError ? error.word : "error");
const message = $derived(error instanceof Error ? error.message : String(error));
</script>

<div class="error" role="alert">
  <strong class="word">{word}</strong>
  <span class="message">{message}</span>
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
}
</style>
