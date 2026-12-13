import assert from "node:assert/strict";
import { test } from "node:test";
import { displayDelta, displayRelative, groups, metricHeat, metrics, perPoint, reportGroups, sortMetrics } from "./tempest";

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
  for (const key of ["blockTotal", "ColdTotal", "DexMargin"]) assert.ok(keys.has(key));
});

test("changing the metric reuses node deltas and highlights only favourable changes", () => {
  const rows = [
    { id: 1, cost: 2, delta: { iceOnSlam: 45, cooldown: 0.04 } },
    { id: 2, cost: 1, delta: { iceOnSlam: -55, cooldown: -0.1 } },
    { id: 3, cost: 4, delta: { iceOnSlam: 60, cooldown: 0 } },
  ];
  const hits = metricHeat(slam, rows);
  assert.deepEqual(Object.keys(hits.nodes), ["1", "3"]);
  assert.equal(hits.max.singleStat, 60);
  const cooldown = metricHeat(metrics.find((m) => m.key === "cooldown")!, rows);
  assert.deepEqual(Object.keys(cooldown.nodes), ["2"]);
  assert.equal(cooldown.nodes[2].s, 0.1);
  assert.equal(cooldown.max.singleStat, 0.1);
  assert.equal(rows[1].delta.cooldown, -0.1);
});
