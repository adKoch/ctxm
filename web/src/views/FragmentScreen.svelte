<script lang="ts">
// A fragment, read-only: a file's content in CodeMirror, a directory's files, or a note that a denylisted path's
// content is withheld (getFragment).
import type { Label } from "../lib/api/types";
import CodeView from "../lib/CodeView.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import { base64Length } from "../lib/visible";

let { context, path }: { context: ScreenContext; path: Label } = $props();

const fragment = $derived(context.api.getFragment(path.raw));
</script>

<section aria-labelledby="fragment-title">
  <h2 id="fragment-title">Fragment <Shown label={path} /></h2>
  {#await fragment}
    <p>Loading the fragment…</p>
  {:then found}
    {#if found.executable}
      <p class="mark" role="note"><strong>EXECUTABLE</strong>: this file is applied with its executable flag set.</p>
    {/if}
    {#if found.withheld}
      <p class="withheld" role="note">
        The content of this path is withheld: it is on ctxm's denylist of secret files (such as <code>.env</code>
        and <code>*.key</code>). Open it in your editor or with the ctxm command line (<code>ctxm diff</code>).
      </p>
    {:else if found.kind === "directory"}
      <h3>Files</h3>
      <ul>
        {#each found.files as file (file.raw)}
          <li>
            <button type="button" class="link" onclick={() => context.open({ kind: "fragment", path: file })}>
              <Shown label={file} />
            </button>
          </li>
        {/each}
      </ul>
    {:else if found.content === null}
      <p>No content.</p>
    {:else if found.content.encoding === "base64"}
      <p>Binary content ({base64Length(found.content.text)} bytes), not shown.</p>
    {:else}
      <CodeView text={found.content.text} nonce={context.nonce} label={`content of ${found.path.shown}`} />
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>
