<script lang="ts">
// A managed file's state as a badge: its own colour and its word (`conflicted`, `modified`, ...).
import type { FileState } from "../api/project-types";
import Badge from "./Badge.svelte";
import { STATE_TONES } from "./status";

let { state }: { state: FileState } = $props();
</script>

<Badge tone={STATE_TONES[state]}>{state}</Badge>
