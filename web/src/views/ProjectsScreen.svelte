<script lang="ts">
// Status: every registered project by its path, with its templates; a folder that is gone is marked missing
// (listProjects).
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";

let { context }: { context: ScreenContext } = $props();

const projects = $derived(context.api.listProjects());
</script>

<section aria-labelledby="projects-title">
  <h2 id="projects-title">Projects</h2>
  {#await projects}
    <p>Loading the projects…</p>
  {:then list}
    {#if list.projects.length === 0}
      <p>No project is registered yet: apply a template to one with <code>ctxm apply</code>.</p>
    {:else}
      <ul class="projects">
        {#each list.projects as project (project.path.raw)}
          <li class={project.presence}>
            {#if project.presence === "missing"}
              <Shown label={project.path} />
              <strong class="tag missing-tag">missing</strong>
              <span class="muted">the folder is gone from disk</span>
            {:else}
              <button
                type="button"
                class="link"
                onclick={() => context.open({ kind: "project", project: project.path })}
              >
                <Shown label={project.path} />
              </button>
            {/if}
            <span class="templates muted">
              {#each project.templates as template (template.raw)}
                <span class="tag"><Shown label={template} /></span>
              {/each}
            </span>
          </li>
        {/each}
      </ul>
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>
