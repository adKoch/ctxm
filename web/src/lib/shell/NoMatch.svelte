<script lang="ts">
// What a filtered list says when nothing matches (REQ-002 §2.3), and how to clear the filter. The filter is text the
// user typed: shown back through `typedText`, its hidden characters as `\u{X}`.
import Button from "../ui/Button.svelte";
import { typedText } from "../visible";

interface Props {
  filter: string;
  /** What the list holds, in the singular ("template"). */
  thing: string;
  clear: () => void;
}

let { filter, thing, clear }: Props = $props();
</script>

<div class="no-match" role="status">
  <p>No {thing} matches <code class="typed">{typedText(filter)}</code>.</p>
  <p>
    <Button onclick={clear}>Clear the filter</Button>
    <span class="muted">or press Esc in the filter box to see them all again.</span>
  </p>
</div>

<style>
.typed {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
</style>
