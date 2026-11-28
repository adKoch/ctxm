<script lang="ts">
// The version of a template a page shows: a labelled native `select`, so the keyboard uses it as any field. The first
// choice is the latest, the template as the library holds it now; then every release, the latest first as the server
// lists them (REQ-010 A1.2). A version the releases do not hold (an address the server refuses) is a choice of its
// own, worded "Version not found", so the field never shows a blank. Versions are plain ASCII.
import type { Release, Version } from "../api/types";

interface Props {
  releases: Release[];
  /** The version shown; none for the latest. */
  selected: Version | undefined;
  choose: (version: Version | undefined) => void;
}

let { releases, selected, choose }: Props = $props();

const unknown = $derived(selected !== undefined && !releases.some((release) => release.version === selected));

// Read from the field's `value`, as the sort choice does: happy-dom does not match `:checked`, so a bound field
// could never be picked in a component test.
function pick(event: Event & { currentTarget: HTMLSelectElement }) {
  const picked = event.currentTarget.value;
  choose(picked === "" ? undefined : picked);
}
</script>

<label class="versions">
  <span>Version</span>
  <select value={selected ?? ""} onchange={pick}>
    <option value="">Latest</option>
    {#each releases as release (release.commit + release.version)}
      <option value={release.version}>{release.version}</option>
    {/each}
    {#if unknown}
      <option value={selected}>Version not found</option>
    {/if}
  </select>
</label>

<style>
.versions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  margin-bottom: var(--space-3);
  font-size: var(--text-sm);
  font-weight: 600;
}
select {
  min-width: 0;
  max-width: 100%;
  font-weight: normal;
}
</style>
