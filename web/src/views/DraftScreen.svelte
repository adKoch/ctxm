<script lang="ts">
// What applying the project's draft would write, read-only (getDraftPreview; REQ-009 §2.4, §2a.7): the draft's
// templates and own files, whether the library moved since it was made, the warning when two versions of a template
// write the same entries, every resulting file with its review, and an opened file's lines marked by where each comes
// from with its difference to the file on disk. Making and applying a draft stay with the CLI; the screen names the
// command that applies exactly this plan.
import type { Label } from "../lib/api/types";
import ClashWarning from "../lib/draft/ClashWarning.svelte";
import DraftFile from "../lib/draft/DraftFile.svelte";
import DraftFileTable from "../lib/draft/DraftFileTable.svelte";
import DraftSetup from "../lib/draft/DraftSetup.svelte";
import { isNoDraft } from "../lib/draft/project-parts";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";

let { context, project }: { context: ScreenContext; project: Label } = $props();

const preview = $derived(context.api.getDraftPreview(project.raw));
/** The raw path of the file opened below the list; none at first. */
let opened = $state<string | null>(null);
</script>

<section aria-labelledby="draft-title">
  <PageHeader id="draft-title">
    {#snippet title()}
      Draft for <Shown label={project} />
    {/snippet}
    {#snippet subtitle()}
      What applying the project's draft would write; nothing is written here.
    {/snippet}
  </PageHeader>
  {#await preview}
    <p>Loading the draft…</p>
  {:then draft}
    {@const shown = draft.files.find((file) => file.path.raw === opened)}
    <DraftSetup {draft} />
    <ClashWarning clashes={draft.clashes} />
    <h3>Files</h3>
    <DraftFileTable files={draft.files} {opened} open={(path) => (opened = path)} />
    {#if shown !== undefined}
      <DraftFile file={shown} />
    {:else}
      <p class="muted">Show a file to see its lines, each marked by where it comes from, and its difference.</p>
    {/if}
    <Card label="apply in the CLI">
      <p class="cli-only">
        The web UI does not apply drafts. To apply exactly this plan, run in the project's folder:
        <code class="command">ctxm apply --yes {draft.planId}</code>
      </p>
    </Card>
  {:catch error}
    {#if isNoDraft(error)}
      <p class="no-draft" role="status">
        This project has no draft. Start one in the project's folder with <code>ctxm draft add &lt;template&gt;</code>.
      </p>
    {:else}
      <ErrorBox {error} />
    {/if}
  {/await}
</section>

<style>
.command {
  overflow-wrap: anywhere;
}
</style>
