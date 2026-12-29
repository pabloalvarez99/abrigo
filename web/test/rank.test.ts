import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { call, type Exports } from "../src/engine";
import { arrange, dearer, excuse, type Appraised, type Placed } from "../src/rank";

const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
const { measures } = ask<{ measures: { id: string }[] }>({ v: 1, op: "catalog" });

const no = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no" };
function all(city: string, heater: string, flames = no): Appraised[] {
  ask({ v: 1, op: "climate", city, csv: readFileSync(new URL(`../../data/climate/${city}.csv`, import.meta.url), "utf8") });
  return measures.map(({ id }) => ask<Appraised>({ v: 1, op: "appraise", city, house: "timber", heater, heats: "part", flames, bills: [], measures: [], measure: id }));
}
const sorted = (list: Appraised[], lead: "warmth" | "money") => arrange(list, ask<{ order: Placed[] }>({ v: 1, op: "order", lead, items: list }).order);

describe("what to fix first", () => {
  const safety = ["co-alarm", "remove-brazier", "remove-second-stove", "ventilation", "water-heater-outside"];
  const wood = all("concepcion", "wood");

  it.each(wood)("$id only claims safety if it is a safety measure", (item) => {
    const poor = { ...item, needed: true, saving: { lo: 0, mid: 100, hi: 200 }, warmer: { lo: 0, mid: 0.1, hi: 0.1 } };
    // With a flued stove, replacing it protects nobody.
    expect(excuse(poor) === "safety").toBe(safety.includes(item.id));
  });

  it("insulating a floor is not sold as protection", () => {
    const floor = wood.find((x) => x.id === "floor-insulation")!;
    expect(floor.kind).toBe("saving");
    expect(floor.cost!.lo).toBeGreaterThan(100_000);
  });

  it("replacing a heater that fumes indoors is a matter of safety", () => {
    for (const x of all("concepcion", "kerosene").filter((x) => ["electric-heater", "heat-pump", "flued-heater"].includes(x.id))) expect(x.kind, x.id).toBe("safety");
  });

  it("puts needed safety first and never a heater that only multiplies the bill", () => {
    for (const city of ["temuco", "concepcion", "coyhaique"]) {
      const list = all(city, "wood");
      expect(dearer(list.find((x) => x.id === "electric-heater")!), city).toBe(true);
      for (const lead of ["warmth", "money"] as const) {
        const order = sorted(list, lead);
        const worth = order.filter((x) => x.worth);
        expect(worth.map((x) => x.id), `${city} ${lead}`).not.toContain("electric-heater");
        expect(worth[0]!.kind, `${city} ${lead}`).toBe("safety");
      }
    }
  }, 60_000); // Fifteen appraisals in three cities, in one thread.
});
