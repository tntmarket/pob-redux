import type { Metrics, TreePower } from "./engine.svelte";
import type { ImpactRow } from "./tree/impact.svelte";

export type Metric = { key: string; label: string; unit?: string; digits?: number; lower?: boolean; hint?: string; spiritRole?: string };
export const groups: { title: string; rows: Metric[] }[] = [
  { title: "I · Hurl", rows: [
    { key: "ice", label: "Ice Burst · hurl", digits: 1, hint: "If passives are fixed on throw. One burst with set I weapon and passives, using the configured movement state." },
    { key: "cooldown", label: "Tempest cooldown", unit: "s", digits: 3, lower: true },
  ] },
  { title: "III · Stampede", rows: [
    { key: "iceOnSlam", label: "Ice Burst · slam", digits: 1, hint: "Estimate for a new burst while moving. Set I supplies the thrown weapon and set III supplies the passives. Compare with the hurl estimate. These are alternatives." },
    { key: "speed", label: "Movement speed", unit: "%" },
    { key: "radius", label: "Burst radius", unit: " m", digits: 1, hint: "Ice Burst area with the mace and shield equipped." },
  ] },
  { title: "II · Bow", rows: [
    { key: "snipe", label: "Snipe avg. hit", digits: 1, hint: "One Icy Blast on a frozen enemy. Includes 30% extra cold from Freezing Mark and empowerment with Barrage." },
    { key: "freeze", label: "Freeze per Salvo", unit: "%", digits: 3, hint: "Expected buildup against the configured enemy with Freezing Mark active. Full seals, one target in every impact, adjusted for accuracy." },
  ] },
  { title: "III · Defence", rows: [
    { key: "ehp", label: "Effective hit pool" }, { key: "block", label: "Block chance", unit: "%", hint: "Capped block chance (uncapped total)." },
    ...["Fire", "Cold", "Lightning", "Chaos"].map((key) => ({ key, label: key + " res", unit: "%", hint: "Capped resistance (uncapped total)." })),
  ] },
  { title: "Spirit · reserved / total", rows: ["Hurl", "Bow", "Stampede"].map((role, i) => ({
    key: `spirit${i + 1}`, label: `Spirit left · ${"I".repeat(i + 1)}`, spiritRole: `${"I".repeat(i + 1)} · ${role}`,
    hint: "Spirit reserved by enabled skills in this set. Comparisons and the report use remaining Spirit. A negative balance means the skills exceed the pool.",
  })) },
  { title: "Gear required · all sets", rows: [
    ...["Str", "Dex", "Int"].map((key) => ({ key, label: key, lower: true, hint: "Maximum item requirement across all sets (smallest surplus or deficit in any set). Excludes gems." })),
  ] },
];
export const metrics: Metric[] = groups.flatMap((g) => g.rows);
export const reportGroups = groups.map(({ title, rows }) => ({
  title,
  rows: rows.flatMap<Metric>((m) => m.lower && !m.unit ? [m, { key: m.key + "Margin", label: m.label + " surplus" }]
    : m.label.endsWith(" res") || m.key === "block" ? [m, { ...m, key: m.key + "Total", label: m.label + " total" }] : [m]),
}));
export const sortMetrics = reportGroups.flatMap((group) => group.rows);

// The engine returns after minus before for both actions. Maximising the
// signed gain per point also puts the smallest refund loss first.
function gainPerPoint(metric: Metric, row: Pick<ImpactRow, "cost" | "delta">) {
  return (metric.lower ? -1 : 1) * perPoint(change(metric, row.delta), row.cost);
}

export function rankImpacts(rows: ImpactRow[], metric: Metric, limit: number | null): ImpactRow[] {
  return rows
    .filter((row) => row.cost > 0 && (limit == null || row.cost <= limit) && change(metric, row.delta) !== 0)
    .sort((a, b) => gainPerPoint(metric, b) - gainPerPoint(metric, a)
      || a.cost - b.cost || a.name.localeCompare(b.name) || a.set - b.set || a.id - b.id);
}

// Compare one additional Megalomaniac notable without charging for a path.
export function bestAnoint(rows: ImpactRow[], metric: Metric): ImpactRow | undefined {
  let best: ImpactRow | undefined;
  let gain = 0;
  for (const row of rows) {
    const value = (metric.lower ? -1 : 1) * change(metric, row.delta);
    if (value > gain || (value === gain && best && (row.name.localeCompare(best.name) || row.id - best.id) < 0)) {
      best = row;
      gain = value;
    }
  }
  return best;
}

export function metricHeat(metric: Metric, rows: Pick<ImpactRow, "id" | "cost" | "delta">[]): Pick<TreePower, "stat" | "nodes" | "max"> {
  const nodes: TreePower["nodes"] = {};
  let singleStat = 0;
  for (const row of rows) {
    const gain = gainPerPoint(metric, row);
    if (gain <= 0) continue;
    nodes[row.id] = { s: gain, dist: row.cost, o: null, d: null, p: null };
    singleStat = Math.max(singleStat, gain);
  }
  return { stat: metric.key, nodes, max: { singleStat, offence: 0, defence: 0, offencePerPoint: 0, defencePerPoint: 0 } };
}

export function display(m: Metric, value: number, signed = false): string {
  if (!Number.isFinite(value)) return "—";
  const digits = signed && Math.abs(value) < 1 ? Math.max(m.digits ?? 0, 3) : m.digits ?? 0;
  const prefix = signed && value > 0 ? "+" : "";
  return prefix + value.toLocaleString("en-US", { maximumFractionDigits: digits }) + (m.unit ?? "");
}
export function perPoint(delta: number, points = 1): number {
  return delta / Math.max(1, points);
}
// Only the signed change is averaged. The resulting stat uses the full path change.
export function displayDelta(m: Metric, delta: number, points = 1): string {
  // Distinguish percentage points from the relative change beside them.
  const amount = m.unit === "%" ? { ...m, unit: " pp" } : m;
  if (points <= 1) return display(amount, delta, true);
  const average = perPoint(delta, points);
  const digits = Math.max(m.digits ?? 0, Math.abs(average) < 0.001 ? 6 : 1);
  return display({ ...amount, digits }, average, true) + "/pt";
}
export function displayRelative(delta: number, base: number | undefined, points = 1): string {
  if (!base || !Number.isFinite(base)) return "—";
  // A smaller attribute deficit is a gain, even when the starting margin is negative.
  const pct = 100 * perPoint(delta, points) / Math.abs(base);
  const digits = Math.abs(pct) < 0.01 ? 6 : 2;
  return (pct > 0 ? "+" : "") + pct.toLocaleString("en-US", { maximumFractionDigits: digits })
    + (points > 1 ? "%/pt" : "%");
}
export function change(m: Metric, delta?: Metrics): number {
  const v = delta?.[m.key] ?? 0;
  return Math.abs(v) < 0.0005 ? 0 : v;
}
export function tone(m: Metric, value: number) {
  return !value ? "var(--fg-3)" : (m.lower ? value < 0 : value > 0) ? "var(--ok)" : "var(--bad)";
}
