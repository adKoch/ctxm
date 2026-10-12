<script lang="ts">
// Compose: a new template joining others by link or by copy, in the order chosen; sent (composeTemplate) only after
// the user confirms what will be stored.
import type { Composed, Join, Label } from "../lib/api/types";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import { typedText } from "../lib/visible";
import TemplateScreen from "./TemplateScreen.svelte";

let { context }: { context: ScreenContext } = $props();

const templates = $derived(context.api.listTemplates());

let name = $state("");
let join: Join = $state("link");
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

function review(event: SubmitEvent) {
  event.preventDefault();
  failure = undefined;
  step = "confirm";
}

async function confirm() {
  step = "sending";
  failure = undefined;
  try {
    composed = await context.api.composeTemplate({ name, join, sources: sources.map((source) => source.raw) });
    step = "done";
  } catch (error) {
    failure = error;
    step = "confirm";
  }
}
</script>

<section aria-labelledby="compose-title">
  <h2 id="compose-title">Compose a template</h2>

  {#if step === "done" && composed}
    <p class="done" role="status">
      Stored template <Shown label={composed.template} /> (by {composed.join}, library commit
      <code>{composed.commit.slice(0, 12)}</code>).
    </p>
    <TemplateScreen {context} name={composed.template} />
  {:else if step === "choose"}
    <form onsubmit={review}>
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

      <h3>Sources, in the order they apply</h3>
      {#if sources.length === 0}
        <p class="muted">None yet; add templates from the list below.</p>
      {:else}
        <ol class="sources">
          {#each sources as source, index (source.raw)}
            <li>
              <Shown label={source} />
              <button
                type="button"
                aria-label={`move ${source.shown} up`}
                disabled={index === 0}
                onclick={() => move(index, -1)}
              >
                ↑
              </button>
              <button
                type="button"
                aria-label={`move ${source.shown} down`}
                disabled={index === sources.length - 1}
                onclick={() => move(index, 1)}
              >
                ↓
              </button>
              <button type="button" aria-label={`remove ${source.shown}`} onclick={() => remove(index)}>Remove</button>
            </li>
          {/each}
        </ol>
      {/if}

      <h3>Templates</h3>
      {#await templates}
        <p>Loading templates…</p>
      {:then list}
        <ul class="available">
          {#each list.templates as template (template.name.raw)}
            <li>
              <button
                type="button"
                aria-label={`add ${template.name.shown}`}
                disabled={chosen.has(template.name.raw)}
                onclick={() => add(template.name)}
              >
                Add
              </button>
              <Shown label={template.name} />
            </li>
          {/each}
        </ul>
      {:catch error}
        <ErrorBox {error} />
      {/await}

      <p><button type="submit" disabled={!ready}>Review</button></p>
    </form>
  {:else}
    <div class="confirm">
      <p>
        Store a new template <code class="typed">{typedText(name)}</code> joining by <strong>{join}</strong>, in this
        order:
      </p>
      <ol>
        {#each sources as source (source.raw)}
          <li><Shown label={source} /></li>
        {/each}
      </ol>
      {#if failure !== undefined}
        <ErrorBox error={failure} />
      {/if}
      <p>
        <button type="button" onclick={confirm} disabled={step === "sending"}>Store the template</button>
        <button type="button" onclick={() => (step = "choose")} disabled={step === "sending"}>Change</button>
      </p>
    </div>
  {/if}
</section>

<style>
.typed {
  white-space: pre;
}
fieldset label {
  display: block;
}
</style>
