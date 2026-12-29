import { describe, expect, it } from "vitest";
import type { Result } from "../src/contract";
import { arrange, evaluate, excuse, type Placed, type Simulate } from "../src/rank";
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

describe("what a card says when a measure does not pay off", async () => {
  const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
  const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
  const { measures } = ask<{ measures: { id: string; free: boolean }[] }>({ v: 1, op: "catalog" });
  const safety = ["co-alarm", "remove-brazier", "remove-second-stove", "ventilation", "water-heater-outside"];
  const price = r(600_000);

  it.each(measures)("$id only claims safety if it is a safety measure", ({ id }) => {
    const item = { id, needs: [], group: "works" as const, cost: price, saving: r(100), warmer: r(0.1), worth: false, refused: false, places: [1, 1] as [number, number] };
    expect(excuse(item)).toBe(safety.includes(id) ? "safety" : "littleForCost");
    expect(excuse({ ...item, saving: r(0), warmer: r(0) })).toBe(safety.includes(id) ? "safety" : "nothing");
  });

  it("insulating a floor is not sold as protection", async () => {
    ask({ v: 1, op: "climate", city: "concepcion", csv: readFileSync(new URL("../../data/climate/concepcion.csv", import.meta.url), "utf8") });
    const flames = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no" };
    const floor = (await evaluate("floor-insulation", false, async (chosen) => ask<Result>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: "wood", heats: "part", flames, bills: [], measures: chosen })))!;
    expect(floor.refused).toBe(false);
    expect(floor.cost!.lo).toBeGreaterThan(100_000);
    expect(excuse(floor)).not.toBe("safety");
  });
});

it("a heater that multiplies the bill never goes up top, however much it warms", async () => {
  const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
  const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
  const flames = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no" };
  for (const city of ["temuco", "concepcion", "coyhaique"]) {
    ask({ v: 1, op: "climate", city, csv: readFileSync(new URL(`../../data/climate/${city}.csv`, import.meta.url), "utf8") });
    const electric = (await evaluate("electric-heater", false, async (chosen) => ask<Result>({ v: 1, op: "simulate", city, house: "timber", heater: "wood", heats: "part", flames, bills: [], measures: chosen })))!;
    expect(electric.saving!.hi, city).toBeLessThan(0);
    for (const lead of ["warmth", "money"]) {
      const { order } = ask<{ order: Placed[] }>({ v: 1, op: "order", lead, items: [electric] });
      expect(order[0]!.worth, `${city} ${lead}`).toBe(false);
    }
  }
});
