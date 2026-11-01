<script lang="ts">
// A status line read out by screen readers and not shown: what the page already shows (a source's new place) is said.
let { text }: { text: string } = $props();
</script>

<p class="announced" role="status">{text}</p>

<style>
.announced {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
</style>
