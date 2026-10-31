<script lang="ts">
// Resolve a conflicted file (getConflict, planResolution, resolveConflict): the user edits the result in the merge
// view against the template's side, reviews what will be written (the change, `EXECUTABLE`, every code-running mark
// and the diff) and confirms; only then is `resolveConflict` sent, with the reviewed request and its plan identifier.
// A refusal is shown by its word, nothing else is sent, and the user reviews again.
import { ApiError } from "../lib/api/client";
import type { ConflictView, Label, ResolutionRequest, ResolutionReview } from "../lib/api/types";
import CodeMarks from "../lib/CodeMarks.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import { lineBreakOf } from "../lib/line-endings";
import MergeEditor from "../lib/MergeEditor.svelte";
import type { ScreenContext } from "../lib/navigation";
import ResolutionReviewPanel from "../lib/ResolutionReviewPanel.svelte";
import Shown from "../lib/Shown.svelte";
import Button from "../lib/ui/Button.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import WithheldNote from "../lib/WithheldNote.svelte";

let { context, project, file }: { context: ScreenContext; project: Label; file: Label } = $props();

const conflict = $derived(context.api.getConflict(project.raw, file.raw));

/** A review the server gave, with the request it reviewed. */
interface Reviewed {
  request: ResolutionRequest;
  review: ResolutionReview;
}

let step: "edit" | "planning" | "review" | "resolving" = $state("edit");
/** The result as the user left it in the merge view; undefined until the user edits it. */
let edited: string | undefined = $state(undefined);
let reviewed: Reviewed | undefined = $state(undefined);
/** The review was refused at confirmation: it must be made again before anything can be confirmed. */
let stale = $state(false);
let failure: unknown = $state(undefined);

function startText(view: ConflictView): string {
  // A missing file (a modify/delete conflict) written again starts from the template's side.
  return edited ?? view.current?.text ?? view.rendered.text;
}

function editable(view: ConflictView): boolean {
  return view.rendered.encoding === "utf-8" && (view.current === null || view.current.encoding === "utf-8");
}

function withContent(view: ConflictView): ResolutionRequest {
  return { project: project.raw, file: file.raw, content: { encoding: "utf-8", text: startText(view) } };
}

/** A missing file left deleted: no content, only ctxm's record changes. */
function keepingDeleted(): ResolutionRequest {
  return { project: project.raw, file: file.raw };
}

async function plan(request: ResolutionRequest) {
  step = "planning";
  failure = undefined;
  try {
    reviewed = { request, review: await context.api.planResolution(request) };
    stale = false;
    step = "review";
  } catch (error) {
    failure = error;
    step = stale ? "review" : "edit";
  }
}

async function confirm({ request, review }: Reviewed) {
  step = "resolving";
  failure = undefined;
  try {
    const resolved = await context.api.resolveConflict({ ...request, planId: review.planId });
    context.replace({ kind: "project", project, resolved });
  } catch (error) {
    failure = error;
    stale = true;
    step = "review";
  }
}

function backToEditing() {
  failure = undefined;
  reviewed = undefined;
  stale = false;
  step = "edit";
}

function isDenied(error: unknown): boolean {
  return error instanceof ApiError && error.word === "denied-path";
}
</script>

<section aria-labelledby="conflict-title">
  <PageHeader id="conflict-title">
    {#snippet title()}
      Resolve <Shown label={file} /> in <Shown label={project} />
    {/snippet}
    {#snippet subtitle()}
      Edit the result against the template's side, review what will be written, then confirm.
    {/snippet}
  </PageHeader>
  {#await conflict}
    <p>Loading the conflict…</p>
  {:then view}
    {#if view.executable}
      <p class="mark" role="note"><strong>EXECUTABLE</strong>: the file has its executable flag set.</p>
    {/if}
    <p><CodeMarks marks={view.marks} /></p>
    {#if !editable(view)}
      <p role="note">
        This file is not UTF-8 text, so the merge view cannot show it. Fix it in your editor, then run
        <code>ctxm resolve</code>
        in the project's folder.
      </p>
    {:else if reviewed !== undefined && step !== "edit"}
      <ResolutionReviewPanel
        review={reviewed.review}
        {failure}
        {stale}
        busy={step === "planning" || step === "resolving"}
        onconfirm={() => reviewed && confirm(reviewed)}
        onreviewagain={() => reviewed && plan(reviewed.request)}
        onback={backToEditing}
      />
    {:else}
      {#if view.current === null}
        <p role="note">
          The file was deleted here while the template changed it. Write it again from the result below, or keep it
          deleted.
        </p>
      {:else if view.firstMarker !== null}
        <p class="muted">
          The first conflict marker is on line {view.firstMarker.line}: <code>{view.firstMarker.text}</code>. Remove
          every marker from the result.
        </p>
      {/if}
      <MergeEditor
        result={startText(view)}
        lineBreak={lineBreakOf(view.current?.text ?? view.rendered.text)}
        rendered={view.rendered.text}
        nonce={context.nonce}
        path={view.path.shown}
        onchange={(text) => (edited = text)}
      />
      {#if failure !== undefined}
        <ErrorBox error={failure} />
      {/if}
      <p class="actions">
        <Button variant="primary" onclick={() => plan(withContent(view))} disabled={step === "planning"}>
          Review the resolution
        </Button>
        {#if view.current === null}
          <Button onclick={() => plan(keepingDeleted())} disabled={step === "planning"}
            >Review keeping it deleted</Button
          >
        {/if}
      </p>
    {/if}
  {:catch error}
    <ErrorBox {error} />
    {#if isDenied(error)}
      <WithheldNote command="ctxm diff" />
      <p>Resolve it in your editor, then run <code>ctxm resolve</code> in the project's folder.</p>
    {/if}
  {/await}
</section>

<style>
/* A path far longer than the page is wide wraps anywhere, every space kept, instead of widening the page. The h2 is
 * PageHeader's, so the selector starts at this screen's own section (and outranks Shown's `white-space: pre`). */
section :global(h2 .shown) {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-2);
}
</style>
