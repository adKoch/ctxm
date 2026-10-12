<script lang="ts">
// The web UI's shell: the screens of the library side (browse, preview, compose) and a way back.
import type { ApiClient } from "./lib/api/client";
import type { Screen, ScreenContext } from "./lib/navigation";
import ComposeScreen from "./views/ComposeScreen.svelte";
import FragmentScreen from "./views/FragmentScreen.svelte";
import LibraryScreen from "./views/LibraryScreen.svelte";
import PreviewScreen from "./views/PreviewScreen.svelte";
import TemplateScreen from "./views/TemplateScreen.svelte";

interface Props {
  /** None when the page was opened without the token `ctxm serve` printed. */
  api: ApiClient | null;
  nonce: string | undefined;
}

let { api, nonce }: Props = $props();

let trail: Screen[] = $state([{ kind: "library" }]);
const screen: Screen = $derived(trail.at(-1) ?? { kind: "library" });

function open(next: Screen) {
  trail = [...trail, next];
}

function back() {
  trail = trail.slice(0, -1);
}

function home(next: Screen) {
  trail = [next];
}

const context: ScreenContext | null = $derived(api === null ? null : { api, nonce, open });
</script>

<header>
  <h1>ctxm</h1>
  {#if context}
    <nav>
      <button type="button" onclick={() => home({ kind: "library" })}>Library</button>
      <button type="button" onclick={() => home({ kind: "compose" })}>Compose</button>
      {#if trail.length > 1}
        <button type="button" onclick={back}>Back</button>
      {/if}
    </nav>
  {/if}
</header>

<main>
  {#if context === null}
    <p role="alert">
      This page needs the address <code>ctxm serve</code> printed, with its <code>#token=</code> part. Open that address
      again.
    </p>
  {:else}
    {#key trail}
      {#if screen.kind === "library"}
        <LibraryScreen {context} />
      {:else if screen.kind === "template"}
        <TemplateScreen {context} name={screen.name} />
      {:else if screen.kind === "preview"}
        <PreviewScreen {context} name={screen.name} />
      {:else if screen.kind === "fragment"}
        <FragmentScreen {context} path={screen.path} />
      {:else}
        <ComposeScreen {context} />
      {/if}
    {/key}
  {/if}
</main>
