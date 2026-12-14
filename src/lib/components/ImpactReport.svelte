<script lang="ts">
  import type { WeaponSetMode } from "$lib/engine.svelte";
  import { ImpactScan, type ImpactRow } from "$lib/tree/impact.svelte";
  import { ANOINT_LIMIT, change, display, displayDelta, displayRelative, rankImpacts, sortMetrics, tone, type Metric } from "$lib/tempest";
  import { build } from "$lib/state/build.svelte";

  let { metric, additions, mode, anointRows, depth, weaponSet, stat, jump, preview }: {
    metric: Metric | null; additions: ImpactScan; mode: "add" | "cut" | "anoint"; anointRows?: ImpactRow[];
    depth: number | null; weaponSet: WeaponSetMode; stat: string | null;
    jump: (id: number) => void; preview: (row: ImpactRow | null, points?: number) => void;
  } = $props();
  const tempest = $derived(metric !== null);
  const cut = $derived(mode === "cut");
  const anoint = $derived(mode === "anoint");
  const refunds = new ImpactScan(() => !cut ? null : {
    cut, depth, stat: tempest ? null : stat, weaponSet, tempest, path: true, rev: build.rev,
  });
  const scan = $derived(cut ? refunds : additions);
  let leaf = $state(false);
  let sort = $state("offence");
  const choices = $derived<Metric[]>(tempest ? sortMetrics : stat ? [{ key: "power", label: stat, digits: 3 }] :
    [{ key: "offence", label: "Offence", unit: "%", digits: 2 }, { key: "defence", label: "Defence", unit: "%", digits: 2 }]);
  const selected = $derived(metric ?? choices.find((m) => m.key === sort) ?? choices[0]);
  const ranked = $derived(anointRows ?? rankImpacts(scan.rows, selected, leaf ? 1 : depth));
  // Batches can move a hovered notable down the list or push it out entirely.
  let hovered = $state.raw<ImpactRow | null>(null);
  function show(row: ImpactRow | null) {
    hovered = row;
    preview(row, row?.cost);
  }
  $effect(() => {
    if (hovered && anointRows && !anointRows.includes(hovered)) show(null);
  });
  function formatDiff(m: Metric, value: number, points: number) {
    if (!tempest) return display(m, value / points, true);
    return displayDelta(m, value, points) + " (" + displayRelative(value, build.sidebar?.metrics?.[m.key], points) + ")";
  }
  $effect(() => {
    scan;
    leaf;
    mode;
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
  {#if !anoint}<label><input type="checkbox" bind:checked={leaf} /> 1 pt only</label>{/if}
</div>
<div class="caption">
  {#if anoint}
    Megalomaniac · Top {ANOINT_LIMIT}{!scan.ready || scan.done < scan.total ? " so far" : ""}
  {:else}
    {cut ? "Least loss per point · includes dependents" : "Highest gain per point · includes path"}
  {/if}
  · {scan.done}/{scan.total}
</div>
<div class="listing">
  {#each ranked as row, index (row.id)}
    {@const diff = change(selected, row.delta)}
    {@const points = row.cost}
    <button class="result" class:anoint onclick={() => jump(row.id)} onmouseenter={() => show(row)} onmouseleave={() => show(null)} onfocus={() => show(row)} onblur={() => show(null)}>
      {#if anoint}<span class="rank">{index + 1}</span>{/if}
      <span class="name">{row.name} {row.set ? "· " + "I".repeat(row.set) : ""}</span>
      <strong style:color={tone(selected, diff)}>{formatDiff(selected, diff, points)}</strong>
      {#if !anoint}
        <span class="cost" title="Points in the complete path, including dependent nodes">{points} pt</span>
        <span class="details">
          {#each choices as m}
            {@const d = change(m, row.delta)}
            {#if m !== selected && d}<span>{m.label} <span style:color={tone(m, d)}>{formatDiff(m, d, points)}</span></span>{/if}
          {/each}
        </span>
      {/if}
    </button>
  {/each}
  {#if scan.error}<div class="caption">{scan.error}</div>
  {:else if !ranked.length && scan.ready && scan.done === scan.total}
    <div class="caption">{anoint ? "No additional notable improves" : "No matching passives change"} {selected.label}</div>
  {/if}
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
  .result.anoint { grid-template-columns: 2ch 1fr auto; column-gap: 10px; }
  .rank { color: var(--fg-3); text-align: right; font-size: var(--fs-xs); }
  .result:hover, .result:focus-visible { background: var(--bg-2); }
  .cost { text-align: right; font-size: var(--fs-xs); }
  .details { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 2px 10px; font-size: var(--fs-xs); }
  .details:not(:empty) { margin-top: 3px; }
</style>
