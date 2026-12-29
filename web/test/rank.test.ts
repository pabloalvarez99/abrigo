import { describe, expect, it } from "vitest";
import type { Result } from "../src/contract";
import { arrange, evaluate, type Placed, type Simulate } from "../src/rank";
import { readFileSync } from "node:fs";
import { call, type Exports } from "../src/engine";

const r = (mid: number) => ({ lo: mid, mid, hi: mid });

/** Insulation is refused until there are vents; costs and effects are made up. */
const simulate: Simulate = async (measures) => {
  const vents = measures.includes("ventilation");
  return {
    blocked: measures.includes("ceiling-insulation") && !vents ? [{ measure: "ceiling-insulation", add: "ventilation" }] : [],
    costs: { ventilation: r(100_000), "ceiling-insulation": r(600_000), "co-alarm": r(20_000), "night-curtains": r(50_000) },
    savingClp: r(measures.includes("ceiling-insulation") ? 14_000 : measures.includes("night-curtains") ? 1_000 : -100),
    warmerC: r(measures.includes("ceiling-insulation") ? 2 : 0),
  } as unknown as Result;
};

describe("what to fix first", () => {
  it("prices a measure together with what safety requires", async () => {
    const roof = (await evaluate("ceiling-insulation", false, simulate))!;
    expect(roof.needs).toEqual(["ventilation"]);
    expect(roof.cost?.mid).toBe(700_000);
    expect(roof.group).toBe("works");
    expect(roof.refused).toBe(false);
  });

  it("is ordered by the engine's economics, with what only protects last", async () => {
    const list = await Promise.all(
      [["co-alarm", false], ["ceiling-insulation", false], ["night-curtains", true]].map(async ([id, free]) => (await evaluate(id as string, free as boolean, simulate))!),
    );
    const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
    const answer = call(instance.exports as unknown as Exports, { v: 1, op: "order", lead: "money", items: list }) as { order: Placed[] };
    expect(arrange(list, answer.order).map((x) => [x.id, x.worth])).toEqual([["night-curtains", true], ["ceiling-insulation", true], ["co-alarm", false]]);
  });
});
