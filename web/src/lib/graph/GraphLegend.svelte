<script lang="ts">
// The graph's legend: the shared lines (`../lineage/legend/`) with the graph's arrowheads (`LibraryGraph.svelte`),
// then where bases are.
import LineageLegend from "../lineage/legend/LineageLegend.svelte";
</script>

<LineageLegend arrows="graph">Bases are at the top; each template is below what it inherits from.</LineageLegend>
