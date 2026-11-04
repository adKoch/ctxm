<script lang="ts">
// The web UI's shell: the screens of the library side (browse, preview, compose), of the project side (status,
// diffs, resolve), each at its own address (src/lib/routes.ts), so the browser's back, forward and reload work.
// Over 200 lines (rule 11) until the split proposed in app-svelte-file-size.md: TSK-087's scope held no other file.
import { onMount } from "svelte";
import type { ApiClient } from "./lib/api/client";
import ErrorBox from "./lib/ErrorBox.svelte";
import type { Screen, ScreenContext } from "./lib/navigation";
import { addressOf, isMissing, type Missing, type Route, routeAt, screenOf } from "./lib/routes";
import { entryAt, entryFor } from "./lib/routes-history";
import Shown from "./lib/Shown.svelte";
import Frame from "./lib/shell/Frame.svelte";
import { sectionOf, sectionTrail, trailOf } from "./lib/shell/trail";
import LeaveQuestion from "./lib/unsaved/LeaveQuestion.svelte";
import { LeaveGuard } from "./lib/unsaved/leave-guard.svelte";
import ComposeScreen from "./views/ComposeScreen.svelte";
import ConflictScreen from "./views/ConflictScreen.svelte";
import FragmentScreen from "./views/FragmentScreen.svelte";
import IncomingScreen from "./views/IncomingScreen.svelte";
import LibraryScreen from "./views/LibraryScreen.svelte";
import LocalDiffScreen from "./views/LocalDiffScreen.svelte";
import PreviewScreen from "./views/PreviewScreen.svelte";
import ProjectScreen from "./views/ProjectScreen.svelte";
import ProjectsScreen from "./views/ProjectsScreen.svelte";
import TemplateEditorScreen from "./views/TemplateEditorScreen.svelte";
import TemplateScreen from "./views/TemplateScreen.svelte";

interface Props {
  /** None when the page was opened without the token `ctxm serve` printed. */
  api: ApiClient | null;
  nonce: string | undefined;
}

let { api, nonce }: Props = $props();

/**
 * What the address shows: a screen, what it names that is not there, or why its names could not be looked up
 * (`route`: what was being looked up, for the sidebar; none before the first address is read).
 */
type View =
  | { kind: "looking-up"; route: Route | null }
  | { kind: "screen"; screen: Screen }
  | { kind: "missing"; missing: Missing }
  | { kind: "failed"; route: Route; error: unknown };

// Raw, not deeply reactive: a breadcrumb link opens a screen made of its Labels, and a history entry must hold plain
// objects (a browser cannot clone a state proxy).
let view = $state.raw<View>({ kind: "looking-up", route: null });
/** Counts the screens shown, so opening the one already shown loads it again. */
let shown = $state(0);
/** Counts the lookups, so only the latest address's answer is shown. */
let lookups = 0;
/** Asks before a move drops unsaved changes; a screen's own `replace` (after its save) does not ask. */
const guard = new LeaveGuard();

function show(next: View) {
  lookups += 1;
  view = next;
  shown += 1;
}

function open(next: Screen) {
  guard.leave(() => openNow(next));
}

function openNow(next: Screen) {
  if (addressOf(next) === window.location.hash) {
    replace(next);
    return;
  }
  window.history.pushState(entryFor(next), "", addressOf(next));
  show({ kind: "screen", screen: next });
}

function replace(next: Screen) {
  window.history.replaceState(entryFor(next), "", addressOf(next));
  show({ kind: "screen", screen: next });
}

/** The address changed outside the UI's buttons: the page loaded or reloaded, Back or Forward, a typed address. */
function arrive() {
  const kept = entryAt(window.history.state, window.location.hash);
  if (kept !== null) {
    show({ kind: "screen", screen: kept.screen });
    return;
  }
  const route = routeAt(window.location.hash);
  if (route === null) {
    show({ kind: "missing", missing: { kind: "missing-screen" } });
    return;
  }
  if (api !== null) {
    lookUp(api, route);
  }
}

function lookUp(client: ApiClient, route: Route) {
  show({ kind: "looking-up", route });
  const lookup = lookups;
  screenOf(client, route).then(
    (next) => lookup === lookups && arrived(next),
    (error: unknown) => lookup === lookups && show({ kind: "failed", route, error }),
  );
}

function arrived(next: Screen | Missing) {
  if (isMissing(next)) {
    show({ kind: "missing", missing: next });
    return;
  }
  replace(next);
}

function popped() {
  guard.moved(arrive, view.kind === "screen" ? view.screen : null);
}

onMount(arrive);

const context: ScreenContext | null = $derived(api === null ? null : { api, nonce, open, replace });

/** What the frame places the view under: its screen, what is missing, or the route being looked up. */
function placeOf(shown: View): Screen | Missing | Route | null {
  switch (shown.kind) {
    case "screen":
      return shown.screen;
    case "missing":
      return shown.missing;
    default:
      return shown.route;
  }
}

const section = $derived(sectionOf(placeOf(view)));
const trail = $derived(
  view.kind === "screen"
    ? trailOf(view.screen)
    : sectionTrail(section, view.kind === "missing" ? "Not found" : undefined),
);
</script>

<svelte:window onpopstate={popped} />

{#if context === null}
  <h1>ctxm</h1>
  <main>
    <p role="alert">
      This page needs the address <code>ctxm serve</code> printed, with its <code>#token=</code> part. Open that address
      again.
    </p>
  </main>
{:else}
  <Frame {section} {trail} {open}>
    {#if view.kind === "looking-up"}
      <p>Loading…</p>
    {:else if view.kind === "failed"}
      <ErrorBox error={view.error} />
    {:else if view.kind === "missing"}
      {@const missing = view.missing}
      <section aria-labelledby="missing-title" class="missing">
        <h2 id="missing-title">Not found</h2>
        <p>
          {#if missing.kind === "missing-template"}
            The library has no template <Shown typed={missing.name} wrap="anywhere" />.
          {:else if missing.kind === "missing-fragment"}
            The library has no fragment <Shown typed={missing.path} wrap="anywhere" />.
          {:else if missing.kind === "missing-project" && missing.gone}
            The folder of the project <Shown typed={missing.project} wrap="anywhere" /> is gone from disk.
          {:else if missing.kind === "missing-project"}
            No project <Shown typed={missing.project} wrap="anywhere" /> is registered.
          {:else if missing.kind === "missing-file"}
            The project <Shown typed={missing.project} wrap="anywhere" /> has no managed file
            <Shown typed={missing.file} wrap="anywhere" />.
          {:else}
            This address names no screen of ctxm.
          {/if}
        </p>
        <p>
          <button type="button" onclick={() => open({ kind: "library" })}>Go to the Library</button>
          <button type="button" onclick={() => open({ kind: "projects" })}>Go to Projects</button>
        </p>
      </section>
    {:else}
      {@const current = view.screen}
      {#key shown}
        {#if current.kind === "library"}
          <LibraryScreen {context} />
        {:else if current.kind === "template"}
          <TemplateScreen {context} name={current.name} />
        {:else if current.kind === "preview"}
          <PreviewScreen {context} name={current.name} />
        {:else if current.kind === "new-template" || current.kind === "edit-template"}
          <TemplateEditorScreen {context} name={current.kind === "edit-template" ? current.name : null} />
        {:else if current.kind === "fragment"}
          <FragmentScreen {context} path={current.path} />
        {:else if current.kind === "compose"}
          <ComposeScreen {context} />
        {:else if current.kind === "projects"}
          <ProjectsScreen {context} />
        {:else if current.kind === "project"}
          <ProjectScreen {context} project={current.project} resolved={current.resolved} />
        {:else if current.kind === "local-diff"}
          <LocalDiffScreen {context} project={current.project} />
        {:else if current.kind === "incoming"}
          <IncomingScreen {context} project={current.project} />
        {:else}
          <ConflictScreen {context} project={current.project} file={current.file} />
        {/if}
      {/key}
    {/if}
  </Frame>
  <LeaveQuestion {guard} />
{/if}
