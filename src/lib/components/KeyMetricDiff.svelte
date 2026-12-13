<script lang="ts">
  import type { Metrics } from "$lib/engine.svelte";
  import { build } from "$lib/state/build.svelte";
  import { change, display, displayDelta, displayRelative, sortMetrics, tone } from "$lib/tempest";

  let { delta, action, refundPoints }: { delta: Metrics; action: string; refundPoints?: number } = $props();
  const rows = $derived(sortMetrics.filter((m) => {
    const d = change(m, delta);
    // Show overcap changes even when capped resistance/block stays fixed.
    return d && !(m.key.endsWith("Total") && d === delta[m.key.slice(0, -5)]);
  }));
</script>

<div class="comparison">
  <div class="heading"><strong>Key Metrics</strong><span>{action}</span></div>
  {#each rows as m (m.key)}
    {@const d = change(m, delta)}
    {@const base = build.sidebar?.metrics?.[m.key]}
    <span>{m.label}</span>
    <span class="number" style:color={tone(m, d)}>{displayDelta(m, d, refundPoints)}</span>
    <span class="number" style:color={tone(m, d)}>({displayRelative(d, base, refundPoints)})</span>
    <span class="number">{base != null ? "→ " + display(m, base + d) : ""}</span>
  {:else}
    <span class="unchanged">No change to key metrics</span>
  {/each}
</div>

<style>
  .comparison {
    display: grid;
    grid-template-columns: minmax(90px, 1fr) auto auto auto;
    gap: 1px 7px;
    margin: 5px 0;
    text-align: left;
    color: var(--fg-1);
    font: var(--fs-xs)/1.45 var(--font-ui);
    white-space: normal;
  }
  .heading { display: flex; justify-content: space-between; gap: 12px; grid-column: 1 / -1; margin-bottom: 2px; }
  .heading strong { color: var(--fg-0); }
  .heading span, .unchanged { color: var(--fg-2); }
  .number { white-space: nowrap; text-align: right; font-variant-numeric: tabular-nums; }
  .unchanged { grid-column: 1 / -1; }
</style>
