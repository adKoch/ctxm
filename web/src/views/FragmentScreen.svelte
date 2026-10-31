<script lang="ts">
// A fragment, read-only: a file's content in CodeMirror (a Markdown file's also as a preview), a directory's files,
// or a note that a denylisted path's content is withheld (getFragment).
import type { Label } from "../lib/api/types";
import CodeView from "../lib/CodeView.svelte";
import ErrorBox from "../lib/ErrorBox.svelte";
import MarkdownFile from "../lib/markdown/MarkdownFile.svelte";
import { isMarkdownPath } from "../lib/markdown/render";
import type { ScreenContext } from "../lib/navigation";
import Shown from "../lib/Shown.svelte";
import Badge from "../lib/ui/Badge.svelte";
import Button from "../lib/ui/Button.svelte";
import Card from "../lib/ui/Card.svelte";
import PageHeader from "../lib/ui/PageHeader.svelte";
import { base64Length } from "../lib/visible";

let { context, path }: { context: ScreenContext; path: Label } = $props();

const fragment = $derived(context.api.getFragment(path.raw));
</script>

<section aria-labelledby="fragment-title">
  <PageHeader id="fragment-title">
    {#snippet title()}
      Fragment <Shown label={path} />
    {/snippet}
  </PageHeader>
  {#await fragment}
    <p>Loading the fragment…</p>
  {:then found}
    {#if found.executable}
      <p class="mark" role="note">
        <Badge tone="danger">EXECUTABLE</Badge>
        This file is applied with its executable flag set.
      </p>
    {/if}
    {#if found.withheld}
      <p class="withheld" role="note">
        The content of this path is withheld: it is on ctxm's denylist of secret files (such as <code>.env</code>
        and <code>*.key</code>). Open it in your editor or with the ctxm command line (<code>ctxm diff</code>).
      </p>
    {:else if found.kind === "directory"}
      <Card>
        {#snippet header()}
          <h3>Files</h3>
        {/snippet}
        <ul class="files">
          {#each found.files as file (file.raw)}
            <li>
              <Button variant="link" onclick={() => context.open({ kind: "fragment", path: file })}>
                <Shown label={file} wrap="anywhere" />
              </Button>
            </li>
          {/each}
        </ul>
      </Card>
    {:else if found.content === null}
      <p>No content.</p>
    {:else if found.content.encoding === "base64"}
      <p>Binary content ({base64Length(found.content.text)} bytes), not shown.</p>
    {:else if isMarkdownPath(found.path.raw)}
      <MarkdownFile text={found.content.text} nonce={context.nonce} name={found.path.shown} />
    {:else}
      <CodeView text={found.content.text} nonce={context.nonce} label={`content of ${found.path.shown}`} />
    {/if}
  {:catch error}
    <ErrorBox {error} />
  {/await}
</section>

<style>
h3 {
  margin: 0;
}
.files {
  list-style: none;
  padding: 0;
}
.files li {
  padding: var(--space-1) 0;
}
.mark,
.withheld {
  border-left: 4px solid var(--color-warning-border);
  padding: var(--space-2) var(--space-3);
  background: var(--color-surface);
  border-radius: var(--radius-sm);
}
</style>
