<script lang="ts">
// Compose: a new template from others in the order chosen, each source followed or copied (ADR-017), with an optional
// Markdown description; sent (composeTemplate) only after the user confirms what will be stored.
import type { Composed, Label } from "../lib/api/types";
import DescriptionDraft from "../lib/compose/DescriptionDraft.svelte";
import type { SourceChoice } from "../lib/compose/order";
import SourceList from "../lib/compose/SourceList.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import MarkdownView from "../lib/markdown/MarkdownView.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import { DEFAULT_SORT, type SortOrder, sortedTemplates } from "../lib/sorting/inherited";
import SortChoice from "../lib/sorting/SortChoice.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import { holdUnsaved } from "../lib/unsaved/unsaved";
import TemplateScreen from "./TemplateScreen.svelte";

let { context }: { context: ScreenContext } = $props();

const templates = $derived(context.api.listTemplates());

let name = $state("");
let sources: SourceChoice[] = $state([]);
let description = $state("");
let order: SortOrder = $state(DEFAULT_SORT);
let step: "choose" | "confirm" | "sending" | "done" = $state("choose");
let failure: unknown = $state(undefined);
let composed = $state<Composed | undefined>(undefined);

const chosen = $derived(new Set(sources.map((source) => source.template.raw)));
const ready = $derived(name !== "" && sources.length > 0);
const described = $derived(description.trim() !== "");
// Anything chosen or typed is unsaved until the template is stored.
holdUnsaved(() => step !== "done" && (name !== "" || sources.length > 0 || description !== ""));

const followed = $derived(
  `following ${composed?.sources.filter((source) => source.follow).length ?? 0} of ${composed?.sources.length ?? 0} sources`,
);

/** A source is copied when added: following it is the user's choice (ADR-017 §4). */
function add(template: Label) {
  sources = [...sources, { template, follow: false }];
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
    composed = await context.api.composeTemplate({
      name,
      sources: sources.map((source) => ({ template: source.template.raw, follow: source.follow })),
      ...(described ? { description } : {}),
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
      Stored template <Shown label={composed.template} wrap="anywhere" /> ({followed}, library commit
      <code>{composed.commit.slice(0, 12)}</code>).
    </p>
    <TemplateScreen {context} name={composed.template} />
  {:else if step === "choose"}
    <form onsubmit={review}>
      <Card label="name">
        <p>
          <label>New template's name <input name="name" bind:value={name} autocomplete="off" spellcheck="false"></label>
        </p>
      </Card>
      <Card>
        {#snippet header()}
          <h3>Sources, in the order they apply</h3>
        {/snippet}
        {#if sources.length === 0}
          <p class="muted">None yet; add templates from the list below.</p>
        {:else}
          <SourceList bind:sources />
        {/if}
      </Card>
      <Card>
        {#snippet header()}
          <h3>Templates</h3>
        {/snippet}
        <SortChoice bind:value={order} label="Sort templates" />
        {#await templates}
          <p>Loading templates…</p>
        {:then list}
          <ul class="available">
            {#each sortedTemplates(list.templates, order) as template (template.name.raw)}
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
      <Card>
        {#snippet header()}
          <h3>Description (optional)</h3>
        {/snippet}
        <DescriptionDraft bind:text={description} nonce={context.nonce} />
      </Card>

      <p><Button variant="primary" type="submit" disabled={!ready}>Review</Button></p>
    </form>
  {:else}
    <div class="confirm">
      <Card label="what will be stored">
        <p>Store a new template <Shown typed={name} wrap="anywhere" />, its sources in this order:</p>
        <ol>
          {#each sources as source (source.template.raw)}
            <li>
              <Shown label={source.template} wrap="anywhere" />
              — {source.follow ? "follows source template changes" : "copied, not followed"}
            </li>
          {/each}
        </ol>
        {#if described}
          <MarkdownView text={description} label="the new template's description" />
        {:else}
          <p class="muted">No description.</p>
        {/if}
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
.available {
  list-style: none;
  padding: 0;
}
.available li,
.buttons {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--space-2);
  padding: var(--space-1) 0;
}
</style>
