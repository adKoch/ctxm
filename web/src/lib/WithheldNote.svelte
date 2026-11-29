<script lang="ts">
// What the UI says in place of a denylisted file's content or diff (docs/api/README.md, Denylist).
import WarningNote from "./ui/WarningNote.svelte";

let { command = "ctxm diff" }: { command?: string } = $props();
</script>

<WarningNote role="note" hook="withheld">
  The content of this file is withheld: it is on ctxm's denylist of secret files (such as <code>.env</code> and
  <code>*.key</code>). See it with <code>{command}</code> or in your editor.
</WarningNote>
