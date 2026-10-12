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
  border: 1px solid #b00020;
  background: #fdecee;
  padding: 0.5rem 0.75rem;
  margin: 0.5rem 0;
}
.word {
  margin-right: 0.5rem;
}
.message {
  white-space: pre-wrap;
}
</style>
