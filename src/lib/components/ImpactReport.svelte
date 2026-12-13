<script lang="ts">
  import { call, type Metrics, type WeaponSetMode } from "$lib/engine.svelte";
  import { change, display, sortMetrics, tone, type Metric } from "$lib/tempest";
  import { build } from "$lib/state/build.svelte";

  type Row = { id: number; name: string; set: number; cost: number; delta: Metrics };
  let { tempest, cut, depth, weaponSet, stat, jump, preview }: {
    tempest: boolean; cut: boolean; depth: number | null; weaponSet: WeaponSetMode; stat: string | null;
    jump: (id: number) => void; preview: (row: Row | null) => void;
  } = $props();
  let rows = $state.raw<Row[]>([]);
  let total = $state(0);
  let done = $state(0);
  let error = $state("");
  let path = $state(false);
  let leaf = $state(false);
  let sort = $state("iceOnSlam");
  const choices = $derived<Metric[]>(tempest ? sortMetrics : stat ? [{ key: "power", label: stat, digits: 3 }] :
    [{ key: "offence", label: "Offence", unit: "%", digits: 2 }, { key: "defence", label: "Defence", unit: "%", digits: 2 }]);
  const selected = $derived(choices.find((m) => m.key === sort) ?? choices[0]);
  const ranked = $derived.by(() => {
    const sign = selected.lower ? -1 : 1;
    return rows.filter((r) => !leaf || r.cost === 1).sort((a, b) =>
      sign * (change(selected, b.delta) - change(selected, a.delta)) || a.cost - b.cost || a.id - b.id);
  });

  $effect(() => {
    const params = { cut, depth: cut ? null : depth, stat: tempest ? null : stat, weaponSet, tempest, path, rev: build.rev };
    let live = true;
    rows = [];
    error = "";
    total = done = 0;
    // Short batches let hover and edits run between engine calls. Drop results
    // from a previous build, weapon mode or revision immediately.
    async function run() {
      const ids = await call<number[]>("report_candidates", params);
      if (!live) return;
      total = ids.length;
      const batch = params.tempest ? 4 : 24;
      const collected: Row[] = [];
      for (let i = 0; live && i < ids.length; i += batch) {
        const part = await call<Row[]>("report_deltas", { ...params, ids: ids.slice(i, i + batch) });
        if (!live) return;
        collected.push(...part.filter((r) => r.delta));
        done = Math.min(i + batch, ids.length);
        if (done === ids.length || i % (batch * 4) === 0) rows = collected.slice();
      }
    }
    run().catch((e) => { if (live) error = String(e); });
    return () => { live = false; preview(null); };
  });
</script>

<div class="tools">
  <select class="select sm" aria-label="Rank by metric" value={selected.key} onchange={(e) => (sort = e.currentTarget.value)}>
    {#each choices as m}<option value={m.key}>{m.label}</option>{/each}
  </select>
  <label><input type="checkbox" bind:checked={path} /> {cut ? "Include dependents" : "Include path"}</label>
  <label><input type="checkbox" bind:checked={leaf} /> 1 pt only</label>
</div>
<div class="caption">{cut ? "Change on refund" : "Change on allocation"} · {path ? "Whole path" : "Node alone"} · {done}/{total}</div>
<div class="listing">
  {#each ranked as row (row.id)}
    {@const diff = change(selected, row.delta)}
    <button class="result" onclick={() => jump(row.id)} onmouseenter={() => preview(row)} onmouseleave={() => preview(null)} onfocus={() => preview(row)} onblur={() => preview(null)}>
      <span class="name">{row.name} {row.set ? "· " + "I".repeat(row.set) : ""}</span>
      <strong style:color={tone(selected, diff)}>{display(selected, diff, true)}</strong>
      <span class="cost" title="Points in the complete path, including dependent nodes">{row.cost ? row.cost + " pt" : "Free"}</span>
      <span class="details">
        {#each choices as m}
          {@const d = change(m, row.delta)}
          {#if m !== selected && d}<span>{m.label} <span style:color={tone(m, d)}>{display(m, d, true)}</span></span>{/if}
        {/each}
      </span>
    </button>
  {/each}
  {#if error}<div class="caption">{error}</div>
  {:else if !ranked.length && done === total}<div class="caption">No matching passives</div>{/if}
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
  .result:hover, .result:focus-visible { background: var(--bg-2); }
  .cost { text-align: right; font-size: var(--fs-xs); }
  .details { grid-column: 1 / -1; display: flex; flex-wrap: wrap; gap: 2px 10px; font-size: var(--fs-xs); }
  .details:not(:empty) { margin-top: 3px; }
</style>
