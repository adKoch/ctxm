<script lang="ts">
// Compose: a new template joining others by link or by copy, in the order chosen; sent (composeTemplate) only after
// the user confirms what will be stored.
import type { Composed, Label } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import TemplateScreen from "./TemplateScreen.svelte";

let { context }: { context: ScreenContext } = $props();

const templates = $derived(context.api.listTemplates());

let name = $state("");
// One choice for every source until TSK-073 gives each its own follow toggle (ADR-017).
let join: "link" | "copy" = $state("link");
let sources: Label[] = $state([]);
let step: "choose" | "confirm" | "sending" | "done" = $state("choose");
let failure: unknown = $state(undefined);
let composed: Composed | undefined = $state(undefined);

const chosen = $derived(new Set(sources.map((source) => source.raw)));
const ready = $derived(name !== "" && sources.length > 0);
function add(label: Label) {
  sources = [...sources, label];
}

function remove(index: number) {
  sources = sources.filter((_, at) => at !== index);
}

function move(index: number, by: -1 | 1) {
  const other = index + by;
  const next = [...sources];
  const [moved] = next.splice(index, 1);
  if (moved !== undefined && other >= 0 && other <= next.length) {
    next.splice(other, 0, moved);
    sources = next;
  }
}

/** How the stored template joined its sources, as long as the screen offers one choice for all. */
function joinOf(stored: Composed): "link" | "copy" {
  return stored.sources.every((source) => source.follow) ? "link" : "copy";
}

function review(event: SubmitEvent) {
  event.preventDefault();
  failure = undefined;
  step = "confirm";
}

async function confirm() {
  step = "sending";
  failure = undefined;
  try {
    const follow = join === "link";
    composed = await context.api.composeTemplate({
      name,
      sources: sources.map((source) => ({ template: source.raw, follow })),
    });
    step = "done";
  } catch (error) {
    failure = error;
    step = "confirm";
  }
}
</script>

<section aria-labelledby="compose-title">
  <PageHeader id="compose-title">
    {#snippet title()}
      Compose a template
    {/snippet}
  </PageHeader>
  {#if step === "done" && composed}
    <p class="done" role="status">
      Stored template <Shown label={composed.template} wrap="anywhere" /> (by {joinOf(composed)}, library commit
      <code>{composed.commit.slice(0, 12)}</code>).
    </p>
    <TemplateScreen {context} name={composed.template} />
  {:else if step === "choose"}
    <form onsubmit={review}>
      <Card label="name and join">
        <p>
          <label>New template's name <input name="name" bind:value={name} autocomplete="off" spellcheck="false"></label>
        </p>
        <fieldset>
          <legend>Join</legend>
          <label
            ><input type="radio" name="join" value="link" bind:group={join}>
            by link: the new template follows later changes of its sources</label
          >
          <label
            ><input type="radio" name="join" value="copy" bind:group={join}>
            by copy: the sources' fragments are copied and recorded as forked</label
          >
        </fieldset>
      </Card>
      <Card>
        {#snippet header()}
          <h3>Sources, in the order they apply</h3>
        {/snippet}
        {#if sources.length === 0}
          <p class="muted">None yet; add templates from the list below.</p>
        {:else}
          <ol class="sources">
            {#each sources as source, index (source.raw)}
              <li>
                <Shown label={source} wrap="anywhere" />
                <Button aria-label={`move ${source.shown} up`} disabled={index === 0} onclick={() => move(index, -1)}>
                  ↑
                </Button>
                <Button
                  aria-label={`move ${source.shown} down`}
                  disabled={index === sources.length - 1}
                  onclick={() => move(index, 1)}
                >
                  ↓
                </Button>
                <Button aria-label={`remove ${source.shown}`} onclick={() => remove(index)}>Remove</Button>
              </li>
            {/each}
          </ol>
        {/if}
      </Card>
      <Card>
        {#snippet header()}
          <h3>Templates</h3>
        {/snippet}
        {#await templates}
          <p>Loading templates…</p>
        {:then list}
          <ul class="available">
            {#each list.templates as template (template.name.raw)}
              <li>
                <Button
                  aria-label={`add ${template.name.shown}`}
                  disabled={chosen.has(template.name.raw)}
                  onclick={() => add(template.name)}
                >
                  Add
                </Button>
                <Shown label={template.name} wrap="anywhere" />
              </li>
            {/each}
          </ul>
        {:catch error}
          <ErrorBox {error} />
        {/await}
      </Card>

      <p><Button variant="primary" type="submit" disabled={!ready}>Review</Button></p>
    </form>
  {:else}
    <div class="confirm">
      <Card label="what will be stored">
        <p>
          Store a new template <Shown typed={name} wrap="anywhere" /> joining by <strong>{join}</strong>, in this order:
        </p>
        <ol>
          {#each sources as source (source.raw)}
            <li><Shown label={source} wrap="anywhere" /></li>
          {/each}
        </ol>
        {#if failure !== undefined}
          <ErrorBox error={failure} />
        {/if}
        <p class="buttons">
          <Button variant="primary" onclick={confirm} disabled={step === "sending"}>Store the template</Button>
          <Button onclick={() => (step = "choose")} disabled={step === "sending"}>Change</Button>
        </p>
      </Card>
    </div>
  {/if}
</section>

<style>
h3 {
  margin: 0;
}
fieldset label {
  display: block;
}
.sources,
.available {
  list-style: none;
  padding: 0;
}
.sources li,
.available li,
.buttons {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-1) 0;
}
</style>
