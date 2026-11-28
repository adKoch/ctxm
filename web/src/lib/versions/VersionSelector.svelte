<script lang="ts">
// The version of a template a page shows: a labelled native `select`, so the keyboard uses it as any field. The first
// choice is the latest, the template as the library holds it now; then every release, the latest first as the server
// lists them (REQ-010 A1.2). An earlier version says in words that it is read-only. Versions are plain ASCII.
import type { Release, Version } from "../api/types";
import Badge from "../ui/Badge.svelte";

interface Props {
  releases: Release[];
  /** The version shown; none for the latest. */
  selected: Version | undefined;
  choose: (version: Version | undefined) => void;
}

let { releases, selected, choose }: Props = $props();

// Read from the field's `value`, as the sort choice does: happy-dom does not match `:checked`, so a bound field
// could never be picked in a component test.
function pick(event: Event & { currentTarget: HTMLSelectElement }) {
  const picked = event.currentTarget.value;
  choose(picked === "" ? undefined : picked);
}
</script>

<div class="versions">
  <label>
    <span>Version</span>
    <select value={selected ?? ""} onchange={pick}>
      <option value="">Latest</option>
      {#each releases as release (release.commit + release.version)}
        <option value={release.version}>{release.version}</option>
      {/each}
    </select>
  </label>
  {#if selected !== undefined}
    <Badge tone="warning">Earlier version, read-only</Badge>
  {/if}
</div>

<style>
.versions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  margin-bottom: var(--space-3);
}
label {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  font-size: var(--text-sm);
  font-weight: 600;
}
select {
  min-width: 0;
  max-width: 100%;
  font-weight: normal;
}
</style>
