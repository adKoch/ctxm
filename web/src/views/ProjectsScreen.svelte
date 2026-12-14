<script lang="ts">
// Status: every registered project as a card, by its path, with its templates and a summary of its files' states
// (listProjects, then getProjectStatus of each present project); a folder that is gone is marked missing.
import type { FileState, Label, ProjectStatus } from "../lib/api/types";
import PresetBadges from "../lib/draft/PresetBadges.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import FilterBox from "../lib/shell/FilterBox.svelte";
import { narrowed } from "../lib/shell/filter";
import NoMatch from "../lib/shell/NoMatch.svelte";
import { focusFilterField } from "../lib/shortcuts-focus";
import Badge from "../lib/ui/Badge.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import { STATE_TONES } from "../lib/ui/status";

let { context }: { context: ScreenContext } = $props();

const projects = $derived(context.api.listProjects());

/** The states a summary counts, the ones needing attention first; unchanged files make a project clean. */
const SUMMARISED: readonly FileState[] = ["conflicted", "modified", "missing", "unreadable"];

function summaryOf(status: ProjectStatus): { state: FileState; count: number }[] {
  return SUMMARISED.map((state) => ({
    state,
    count: status.files.filter((file) => file.state === state).length,
  })).filter(({ count }) => count > 0);
}

let filter = $state("");

function clearFilter() {
  filter = "";
  focusFilterField();
}
</script>

<section aria-labelledby="projects-title">
  <PageHeader id="projects-title">
    {#snippet title()}
      Projects
    {/snippet}
    {#snippet subtitle()}
      Every project a template was applied to, with the state of its managed files.
    {/snippet}
  </PageHeader>
  <FilterBox bind:value={filter} label="Filter projects" />
  {#await projects}
    <p>Loading the projects…</p>
  {:then list}
    {@const shown = narrowed(list.projects, filter, (project) => project.path.shown)}
    {#if list.projects.length === 0}
      <p>No project is registered yet: apply a template to one with <code>ctxm apply</code>.</p>
    {:else if shown.length === 0}
      <NoMatch {filter} thing="project" clear={clearFilter} />
    {:else}
      <ul class="projects">
        {#each shown as project (project.path.raw)}
          <li class={project.presence}>
            <Card label={`project ${project.path.shown}`}>
              {#snippet header()}
                <span class="path">
                  {#if project.presence === "missing"}
                    <Shown label={project.path} wrap="anywhere" />
                  {:else}
                    <Button variant="link" onclick={() => context.open({ kind: "project", project: project.path })}>
                      <Shown label={project.path} wrap="anywhere" />
                    </Button>
                  {/if}
                </span>
              {/snippet}
              {#if project.presence === "missing"}
                <div class="summary">
                  <Badge tone={STATE_TONES.missing}>missing</Badge>
                  <span class="muted">the folder is gone from disk</span>
                </div>
                {@render fallbackTemplates(project.templates)}
              {:else}
                {#await context.api.getProjectStatus(project.path.raw)}
                  <div class="summary">
                    <span class="muted">Reading its state…</span>
                  </div>
                  {@render fallbackTemplates(project.templates)}
                {:then status}
                  {@const summary = summaryOf(status)}
                  <div class="summary">
                    {#if status.files.length === 0}
                      <span class="muted">no managed files</span>
                    {:else if summary.length === 0}
                      <Badge tone="success">clean</Badge>
                      <span class="muted">
                        {status.files.length}
                        {status.files.length === 1 ? "file" : "files"}
                        as ctxm wrote them
                      </span>
                    {:else}
                      {#each summary as { state, count } (state)}
                        <Badge tone={STATE_TONES[state]}>{count} {state}</Badge>
                      {/each}
                    {/if}
                  </div>
                  {@render instanceTemplates(status.templates)}
                {:catch error}
                  <div class="summary">
                    <ErrorBox {error} />
                  </div>
                  {@render fallbackTemplates(project.templates)}
                {/await}
              {/if}
            </Card>
          </li>
        {/each}
      </ul>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

{#snippet instanceTemplates(_templates: ProjectStatus["templates"])}
  <p class="templates">
    <span class="muted">{_templates.length === 1 ? "Template" : "Templates"}:</span>
    {#each _templates as template (template.label.raw)}
      <span class="template-item">
        <span class="tag"><Shown label={template.label} wrap="anywhere" /></span>
        <PresetBadges presets={template.presets} />
      </span>
    {/each}
  </p>
{/snippet}

{#snippet fallbackTemplates(_templates: Label[])}
  <p class="templates">
    <span class="muted">{_templates.length === 1 ? "Template" : "Templates"}:</span>
    {#each _templates as template (template.raw)}
      <span class="tag"><Shown label={template} wrap="anywhere" /></span>
    {/each}
  </p>
{/snippet}

<style>
.projects {
  list-style: none;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 20rem), 1fr));
  gap: 0 var(--space-4);
}
.path {
  min-width: 0;
}
.path :global(.btn) {
  text-align: left;
}
.summary {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  /* A div, not a p: a refused status shows an ErrorBox (a div) here. Spaced as the paragraphs around it. */
  margin: var(--space-3) 0;
}
.templates {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1);
}
.templates .tag {
  margin: 0;
}
.template-item {
  display: inline-flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-1);
}
</style>
