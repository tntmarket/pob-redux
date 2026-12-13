import assert from "node:assert/strict";
import { test } from "node:test";
import { displayDelta, metrics } from "./tempest";

const slam = metrics.find((m) => m.key === "iceOnSlam")!;

test("Remove branch averages the full signed change before rounding", () => {
  assert.equal(displayDelta(slam, -404.6, 5), "-80.9/pt");
  assert.equal(displayDelta(slam, -10.48, 3), "-3.5/pt");
  assert.equal(displayDelta(metrics.find((m) => m.key === "speed")!, -5, 2), "-2.5%/pt");
  assert.equal(displayDelta(metrics.find((m) => m.key === "cooldown")!, 0.001, 5), "+0.0002s/pt");
});

test("other comparisons keep the total change", () => {
  assert.equal(displayDelta(slam, -51.79, 1), "-51.8");
  assert.equal(displayDelta(slam, 404.6), "+404.6");
});
