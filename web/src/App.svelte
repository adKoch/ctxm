<script lang="ts">
// The web UI's shell: the screens of the library side (browse, preview, compose), of the project side (status,
// diffs, resolve) and a way back.
import type { ApiClient } from "./lib/api/client";
import type { Screen, ScreenContext } from "./lib/navigation";
import ComposeScreen from "./views/ComposeScreen.svelte";
import ConflictScreen from "./views/ConflictScreen.svelte";
import FragmentScreen from "./views/FragmentScreen.svelte";
import IncomingScreen from "./views/IncomingScreen.svelte";
import LibraryScreen from "./views/LibraryScreen.svelte";
import LocalDiffScreen from "./views/LocalDiffScreen.svelte";
import PreviewScreen from "./views/PreviewScreen.svelte";
import ProjectScreen from "./views/ProjectScreen.svelte";
import ProjectsScreen from "./views/ProjectsScreen.svelte";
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

function replace(next: Screen) {
  trail = [...trail.slice(0, -1), next];
}

function back() {
  trail = trail.slice(0, -1);
}

function home(next: Screen) {
  trail = [next];
}

const context: ScreenContext | null = $derived(api === null ? null : { api, nonce, open, replace });
</script>

<header>
  <h1>ctxm</h1>
  {#if context}
    <nav>
      <button type="button" onclick={() => home({ kind: "library" })}>Library</button>
      <button type="button" onclick={() => home({ kind: "compose" })}>Compose</button>
      <button type="button" onclick={() => home({ kind: "projects" })}>Projects</button>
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
      {:else if screen.kind === "compose"}
        <ComposeScreen {context} />
      {:else if screen.kind === "projects"}
        <ProjectsScreen {context} />
      {:else if screen.kind === "project"}
        <ProjectScreen {context} project={screen.project} resolved={screen.resolved} />
      {:else if screen.kind === "local-diff"}
        <LocalDiffScreen {context} project={screen.project} />
      {:else if screen.kind === "incoming"}
        <IncomingScreen {context} project={screen.project} />
      {:else}
        <ConflictScreen {context} project={screen.project} file={screen.file} />
      {/if}
    {/key}
  {/if}
</main>
