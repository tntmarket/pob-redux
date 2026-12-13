<script lang="ts">
  import type { WeaponSetMode } from "$lib/engine.svelte";
  import { ImpactScan, type ImpactRow } from "$lib/tree/impact.svelte";
  import { change, display, displayDelta, displayRelative, perPoint, sortMetrics, tone, type Metric } from "$lib/tempest";
  import { build } from "$lib/state/build.svelte";

  let { metric, additions, cut, depth, weaponSet, stat, jump, preview }: {
    metric: Metric | null; additions: ImpactScan; cut: boolean; depth: number | null; weaponSet: WeaponSetMode; stat: string | null;
    jump: (id: number) => void; preview: (row: ImpactRow | null, points?: number) => void;
  } = $props();
  let path = $state(false);
  const tempest = $derived(metric !== null);
  const useAdditions = $derived(tempest && !cut && !path);
  const separate = new ImpactScan(() => useAdditions ? null : {
    cut, depth: cut ? null : depth, stat: tempest ? null : stat, weaponSet, tempest, path, rev: build.rev,
  });
  const scan = $derived(useAdditions ? additions : separate);
  let leaf = $state(false);
  let sort = $state("offence");
  const choices = $derived<Metric[]>(tempest ? sortMetrics : stat ? [{ key: "power", label: stat, digits: 3 }] :
    [{ key: "offence", label: "Offence", unit: "%", digits: 2 }, { key: "defence", label: "Defence", unit: "%", digits: 2 }]);
  const selected = $derived(metric ?? choices.find((m) => m.key === sort) ?? choices[0]);
  const average = $derived(tempest && path);
  function score(row: ImpactRow) {
    return perPoint(change(selected, row.delta), average ? row.cost : 1);
  }
  function formatDiff(m: Metric, value: number, points: number) {
    if (!tempest) return display(m, value, true);
    if (!value) return "0";
    return displayDelta(m, value, points) + " (" + displayRelative(value, build.sidebar?.metrics?.[m.key], points) + ")";
  }
  const ranked = $derived.by(() => {
    const sign = selected.lower ? -1 : 1;
    return scan.rows.filter((r) => !leaf || r.cost === 1).sort((a, b) =>
      sign * (score(b) - score(a)) || a.cost - b.cost || a.id - b.id);
  });

  $effect(() => {
    scan;
    path;
    cut;
    build.rev;
    weaponSet;
    depth;
    selected;
    return () => preview(null);
  });
</script>

<div class="tools">
  {#if metric}
    <strong>{metric.label}</strong>
  {:else}
    <select class="select sm" aria-label="Rank by metric" value={selected.key} onchange={(e) => (sort = e.currentTarget.value)}>
      {#each choices as m}<option value={m.key}>{m.label}</option>{/each}
    </select>
  {/if}
  <label><input type="checkbox" bind:checked={path} /> {cut ? "Include dependents" : "Include path"}</label>
  <label><input type="checkbox" bind:checked={leaf} /> 1 pt only</label>
</div>
<div class="caption">{cut ? "Change on refund" : "Change on allocation"} · {average ? "Average per point" : path ? "Whole path" : "Node alone"} · {scan.done}/{scan.total}</div>
<div class="listing">
  {#each ranked as row (row.id)}
    {@const diff = change(selected, row.delta)}
    {@const points = average ? row.cost : 1}
    <button class="result" onclick={() => jump(row.id)} onmouseenter={() => preview(row, points)} onmouseleave={() => preview(null)} onfocus={() => preview(row, points)} onblur={() => preview(null)}>
      <span class="name">{row.name} {row.set ? "· " + "I".repeat(row.set) : ""}</span>
      <strong style:color={tone(selected, diff)}>{formatDiff(selected, diff, points)}</strong>
      <span class="cost" title="Points in the complete path, including dependent nodes">{row.cost ? row.cost + " pt" : "Free"}</span>
      <span class="details">
        {#each choices as m}
          {@const d = change(m, row.delta)}
          {#if m !== selected && d}<span>{m.label} <span style:color={tone(m, d)}>{formatDiff(m, d, points)}</span></span>{/if}
        {/each}
      </span>
    </button>
  {/each}
  {#if scan.error}<div class="caption">{scan.error}</div>
  {:else if !ranked.length && scan.done === scan.total}<div class="caption">No matching passives</div>{/if}
</div>

<style>
  .tools, .caption { display: flex; gap: 8px; flex-wrap: wrap; padding: 6px 10px; align-items: center; font-size: var(--fs-xs); }
  .tools label { display: flex; gap: 4px; align-items: center; }
  .caption, .cost, .details { color: var(--fg-3); }
  .listing { min-height: 0; overflow-y: auto; }
  .tools { color: var(--fg-1); }
  .tools label { white-space: nowrap; }
  .tools select { max-width: 148px; }
  .result .details, .caption, .cost { color: var(--fg-2); }
  .result { appearance: none; background: transparent; border: 0; color: var(--fg-1); cursor: pointer; display: grid; width: 100%; grid-template-columns: 1fr auto 40px; align-items: baseline; text-align: left; column-gap: 6px; font-size: var(--fs-sm); padding: 7px 10px; border-top: 1px solid var(--line-1); font-variant-numeric: tabular-nums; }
  .result strong { white-space: nowrap; }
  .result:hover, .result:focus-visible { background: var(--bg-2); }
  .cost { text-align: right; font-size: var(--fs-xs); }
  .details { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 2px 10px; font-size: var(--fs-xs); }
  .details:not(:empty) { margin-top: 3px; }
</style>
