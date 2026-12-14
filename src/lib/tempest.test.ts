import assert from "node:assert/strict";
import { test } from "node:test";
import { displayDelta, displayRelative, groups, metricHeat, metrics, perPoint, rankImpacts, reportGroups, sortMetrics, topAnoints } from "./tempest";

const slam = metrics.find((m) => m.key === "iceOnSlam")!;

test("a six-node allocation uses the full path gain and the original baseline", () => {
  const delta = 34.349364;
  assert.equal(displayDelta(slam, delta, 6), "+5.7/pt");
  assert.equal(displayRelative(delta, 2836.10754, 6), "+0.2%/pt");
  assert.equal(displayRelative(120, 1000, 6), "+2%/pt");
  assert.ok(perPoint(delta, 6) < perPoint(20, 2));
  assert.equal(perPoint(20, 0), 20);
});

test("Remove branch averages the full signed change before rounding", () => {
  assert.equal(displayDelta(slam, -404.6, 5), "-80.9/pt");
  assert.equal(displayDelta(slam, -10.48, 3), "-3.5/pt");
  assert.equal(displayDelta(metrics.find((m) => m.key === "speed")!, -5, 2), "-2.5 pp/pt");
  assert.equal(displayDelta(metrics.find((m) => m.key === "cooldown")!, 0.001, 5), "+0.0002s/pt");
});

test("relative changes use the current stat and the same point count as the amount", () => {
  assert.equal(displayRelative(-404.62254, 2836.10754, 5), "-2.85%/pt");
  assert.equal(displayRelative(-51.79356, 2836.10754), "-1.83%");
  assert.equal(displayRelative(5, -20), "+25%");
  assert.equal(displayRelative(5, 0), "—");
  assert.equal(displayRelative(5, undefined), "—");
  assert.equal(displayRelative(0.001, 100), "+0.001%");
});

test("other comparisons keep the total change", () => {
  assert.equal(displayDelta(slam, -51.79, 1), "-51.8");
  assert.equal(displayDelta(slam, 404.6), "+404.6");
});

test("the report offers every sidebar metric in its group, plus totals and surplus", () => {
  const keys = new Set(sortMetrics.map((m) => m.key));
  assert.equal(keys.size, sortMetrics.length);
  for (const group of groups) {
    const options = reportGroups.find((g) => g.title === group.title)!.rows;
    for (const metric of group.rows) assert.ok(options.includes(metric));
  }
  for (const key of ["blockTotal", "ColdTotal", "DexMargin", "spirit1", "spirit2", "spirit3"]) assert.ok(keys.has(key));
});

test("changing the metric reuses node deltas and highlights only favourable changes", () => {
  const rows = [
    { id: 1, cost: 2, delta: { iceOnSlam: 45, cooldown: 0.04 } },
    { id: 2, cost: 1, delta: { iceOnSlam: -55, cooldown: -0.1 } },
    { id: 3, cost: 4, delta: { iceOnSlam: 60, cooldown: 0 } },
  ];
  const hits = metricHeat(slam, rows);
  assert.deepEqual(Object.keys(hits.nodes), ["1", "3"]);
  assert.equal(hits.max.singleStat, 22.5);
  assert.equal(hits.nodes[3].s, 15);
  const cooldown = metricHeat(metrics.find((m) => m.key === "cooldown")!, rows);
  assert.deepEqual(Object.keys(cooldown.nodes), ["2"]);
  assert.equal(cooldown.nodes[2].s, 0.1);
  assert.equal(cooldown.max.singleStat, 0.1);
  assert.equal(rows[1].delta.cooldown, -0.1);
});

function row(id: number, cost: number, iceOnSlam: number, cooldown = 0) {
  return { id, cost, name: String(id), set: 0, delta: { iceOnSlam, cooldown } };
}

test("Anoint ranks individual gains, keeps ties stable and favours lower cooldowns", () => {
  const rows = [row(1, 0, 10, 0.1), row(3, 0, 50, 0), row(2, 0, 50, -0.165), row(4, 0, -5, -0.2)];
  const cooldown = metrics.find((m) => m.key === "cooldown")!;
  assert.deepEqual(topAnoints(rows, slam).map((r) => r.id), [2, 3, 1]);
  assert.deepEqual(topAnoints(rows, cooldown).map((r) => r.id), [4, 2]);
  assert.deepEqual(topAnoints(rows.slice(0, 2), cooldown), []);
  assert.deepEqual(topAnoints([row(1, 0, 0), row(2, 0, -5), row(3, 0, 1e-10)], slam), []);
  assert.equal(displayDelta(slam, 50, 0), "+50");
  assert.equal(displayRelative(50, 200, 0), "+25%");
});

test("Anoint ranks the entire scan before taking 20 and leaves cached rows intact", () => {
  const rows = Array.from({ length: 25 }, (_, i) => row(i + 1, 0, i + 1));
  const ranked = topAnoints(rows, slam);
  assert.deepEqual(ranked.map((r) => r.id), Array.from({ length: 20 }, (_, i) => 25 - i));
  assert.equal(rows[0].id, 1);
  const heat = metricHeat(slam, ranked);
  assert.equal(Object.keys(heat.nodes).length, 20);
  assert.equal(heat.nodes[5], undefined);
  assert.equal(heat.nodes[6].s, 6);
  assert.equal(heat.max.singleStat, 25);
});

test("Add ranks the full gain per point, with shorter routes first for ties", () => {
  const rows = [row(1, 10, 120), row(2, 2, 30), row(3, 1, 15), row(4, 11, 990), row(5, 0, 300)];
  assert.deepEqual(rankImpacts(rows, slam, 10).map((r) => r.id), [3, 2, 1]);
  assert.deepEqual(rankImpacts(rows, slam, 1).map((r) => r.id), [3]);
  assert.deepEqual(rankImpacts(rows, slam, null).map((r) => r.id), [4, 3, 2, 1]);
});

test("Cut ranks the least sacrifice per point and filters zeroes for the selected metric", () => {
  const rows = [
    row(1, 1, -7, 0.02), row(2, 10, -20, 0.03), row(3, 11, -1), row(4, 2, 0, 0.01),
    row(5, 1, -0.00000001), row(6, 5, -25), row(7, 3, 9),
  ];
  assert.deepEqual(rankImpacts(rows, slam, 10).map((r) => r.id), [7, 2, 6, 1]);
  const cooldown = metrics.find((m) => m.key === "cooldown")!;
  assert.deepEqual(rankImpacts(rows, cooldown, 10).map((r) => r.id), [2, 4, 1]);
  assert.deepEqual(rankImpacts(rows, cooldown, 1).map((r) => r.id), [1]);
});
