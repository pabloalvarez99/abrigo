import { describe, expect, it } from "vitest";
import type { Result } from "../src/contract";
import { evaluate, rank, type Simulate } from "../src/rank";

const r = (mid: number) => ({ lo: mid, mid, hi: mid });

/** Insulation is refused until there are vents; costs and effects are made up. */
const simulate: Simulate = async (measures) => {
  const vents = measures.includes("ventilation");
  return {
    blocked: measures.includes("ceiling-insulation") && !vents ? [{ measure: "ceiling-insulation", add: "ventilation" }] : [],
    costs: { ventilation: r(100_000), "ceiling-insulation": r(600_000), "co-alarm": r(20_000), curtains: r(50_000) },
    savingClp: r(measures.includes("ceiling-insulation") ? 14_000 : measures.includes("curtains") ? 1_000 : -100),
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

  it("puts free first, then yield per peso, and safety-only last", async () => {
    const list = await Promise.all(
      [["co-alarm", false], ["ceiling-insulation", false], ["curtains", true]].map(([id, free]) => evaluate(id as string, free as boolean, simulate)),
    );
    expect(rank(list.map((x) => x!)).map((x) => [x.id, x.worth])).toEqual([["curtains", true], ["ceiling-insulation", true], ["co-alarm", false]]);
  });
});
