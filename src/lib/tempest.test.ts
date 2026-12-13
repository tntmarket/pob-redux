import assert from "node:assert/strict";
import { test } from "node:test";
import { displayDelta, displayRelative, metrics } from "./tempest";

const slam = metrics.find((m) => m.key === "iceOnSlam")!;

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
