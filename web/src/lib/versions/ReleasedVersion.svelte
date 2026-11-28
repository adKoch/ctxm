<script lang="ts">
// Which release a template's page shows, said in words from the server's answer (`Template.version`), apart from the
// selector, so it is said while the versions are loading or when they failed; with the way back to the latest.
import type { Version } from "../api/types";
import Badge from "../ui/Badge.svelte";
import Button from "../ui/Button.svelte";

let { version, showLatest }: { version: Version; showLatest: () => void } = $props();
</script>

<p class="released" role="status">
  <Badge tone="warning">Released version, read-only</Badge>
  <span>Version {version}</span>
  <Button variant="link" onclick={showLatest}>Show the latest</Button>
</p>

<style>
.released {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  margin: 0 0 var(--space-3);
}
</style>
