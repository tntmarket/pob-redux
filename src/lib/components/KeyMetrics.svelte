<script lang="ts">
  import { build } from "$lib/state/build.svelte";
  import { change, display, displayDelta, displayRelative, groups, tone } from "$lib/tempest";
  import type { Metrics } from "$lib/engine.svelte";
  import CardHead from "./CardHead.svelte";

  let { values }: { values: Metrics } = $props();
  let open = $state(true);
  const preview = $derived(build.metricPreview);
</script>

<CardHead {open} title="Fixed weapon roles and combat phases. Offence below follows PoB's selected skill and global configuration." onclick={() => (open = !open)}>
  {#snippet name()}Key Metrics{/snippet}
  {#snippet extra()}{preview ? (preview.cut == null ? "" : preview.cut ? "Cut " : "Add ") + (preview.points && preview.points > 1 ? preview.points + " pt · " : "") + preview.name : ""}{/snippet}
</CardHead>
{#if open}
  <div class="metrics">
    {#each groups as group}
      <div class="role">{group.title}</div>
      {#each group.rows as m}
        {@const margin = values[m.key + "Margin"]}
        {@const total = values[m.key + "Total"]}
        {@const capacity = values[m.key + "Capacity"]}
        {@const value = values[m.key]}
        {@const direct = change(m, preview?.delta)}
        {@const metric = direct ? m : margin != null ? { key: m.key + "Margin", label: m.label } : total != null ? { ...m, key: m.key + "Total" } : m}
        {@const diff = change(metric, preview?.delta)}
        <div class="metric" title={(m.hint ?? m.label) + (m.key === "freeze" && values.shots ? " " + values.shots + " shots." : "")}>
          <span>{m.spiritRole ?? m.label}</span>
          {#if diff}
            <span class="delta" style:color={tone(metric, diff)}>
              <span>{displayDelta(metric, diff, preview?.points)}{!direct ? margin != null ? " spare" : " total" : ""}</span>
              <span>({displayRelative(diff, values[metric.key], preview?.points)})</span>
            </span>
          {/if}
          {#if m.spiritRole && capacity != null && value != null}
            <span class="value" class:low={value < 0}>{capacity - value} / {capacity}
              <span class="detail" class:low={value < 0}>({Math.abs(value)} {value < 0 ? "over" : "free"})</span>
            </span>
          {:else}
            <span class="value">{display(m, value)}
              {#if margin != null}<span class="detail" class:low={margin < 0}>({display(m, margin, true)})</span>
              {:else if total != null && total !== value}<span class="detail">({total}%)</span>{/if}
            </span>
          {/if}
        </div>
      {/each}
    {/each}
  </div>
{/if}

<style>
  .metrics { padding: 0 10px 9px; font-size: var(--fs-sm); font-variant-numeric: tabular-nums; }
  .role { color: var(--fg-3); font-size: var(--fs-xs); font-weight: 600; margin: 7px 0 2px; }
  .metric { display: flex; align-items: baseline; gap: 6px; line-height: 1.45; }
  .metric > :first-child { flex: 1; }
  .value { font-weight: 550; white-space: nowrap; }
  .detail, .delta { color: var(--fg-3); font-size: var(--fs-xs); }
  .delta { text-align: right; }
  .delta > span { white-space: nowrap; }
  .low { color: var(--bad); }
</style>
