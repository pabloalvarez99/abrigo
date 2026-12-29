import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { call, type Exports } from "../src/engine";
import { arrange, dearer, excuse, type Appraised, type Placed } from "../src/rank";

const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
const { measures } = ask<{ measures: { id: string }[] }>({ v: 1, op: "catalog" });

const no = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no", vents: "unknown", coAlarm: "unknown" };
function all(city: string, heater: string, flames = no): Appraised[] {
  ask({ v: 1, op: "climate", city, csv: readFileSync(new URL(`../../data/climate/${city}.csv`, import.meta.url), "utf8") });
  return measures.map(({ id }) => ask<Appraised>({ v: 1, op: "appraise", city, house: "timber", heater, woodStove: "double", heats: "part", flames: { ...flames, flueChecked: "yes" }, bills: [], measures: [], measure: id }));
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

describe("the orchestrator's four safety rules", () => {
  const home = (heater: string, flames: Record<string, string>) => sorted(all("concepcion", heater, { ...no, ...flames }), "warmth");

  it("takes the brazier out before anything is bought", { timeout: 30_000 }, () => {
    const first = home("wood", { brazier: "yes" }).filter((x) => x.worth)[0]!;
    expect([first.id, first.cost]).toEqual(["remove-brazier", null]);
  });

  it("never puts the heat pump first with a paraffin stove", { timeout: 30_000 }, () => {
    const dangers = home("kerosene", {}).filter((x) => x.worth && x.kind === "safety").map((x) => x.cost?.mid ?? 0);
    expect(dangers).toEqual([...dangers].sort((a, b) => a - b));
  });

  it.each([{ vents: "no", coAlarm: "yes" }, { vents: "yes", coAlarm: "unknown" }, {}])("with a gas cooker, refuses to close the house: %o", { timeout: 30_000 }, (answers) => {
    const list = home("wood", { gasCooker: "yes", ...answers });
    for (const id of ["ceiling-insulation", "wall-insulation", "floor-insulation", "double-glazing", "draughtproofing"]) {
      const x = list.find((y) => y.id === id)!;
      expect([x.refused, x.worth, x.needs, x.reason?.es.length! > 0], id).toEqual([true, false, [], true]);
    }
  });

  it("offers it once both are confirmed, without charging for them again", { timeout: 30_000 }, () => {
    const roof = home("wood", { gasCooker: "yes", vents: "yes", coAlarm: "yes" }).find((x) => x.id === "ceiling-insulation")!;
    expect([roof.refused, roof.needs]).toEqual([false, []]);
    const plain = home("wood", {}).find((x) => x.id === "ceiling-insulation")!;
    expect(roof.cost!.mid).toBeLessThan(plain.cost!.mid);
  });

  it("never suggests turning down below 18 °C, including homes that do reach it", () => {
    const insulated = ["ventilation", "co-alarm", "night-curtains", "ceiling-insulation", "wall-insulation", "floor-insulation", "double-glazing", "draughtproofing"];
    let offered = 0;
    for (const city of ["santiago", "concepcion"]) {
      ask({ v: 1, op: "climate", city, csv: readFileSync(new URL(`../../data/climate/${city}.csv`, import.meta.url), "utf8") });
      for (const house of ["brick", "timber", "flat-east"]) {
        for (const [done, heats] of [[[], "part"], [insulated, "all"]] as const) {
          const r = ask<{ applied: string[]; night: { coldestC: { lo: number } } }>({ v: 1, op: "simulate", city, house, heater: "wood", woodStove: "double", heats, flames: { ...no, vents: "yes", coAlarm: "yes", flueChecked: "yes" }, bills: [], measures: [...done, "lower-thermostat"] });
          if (!r.applied.includes("lower-thermostat")) continue;
          offered++;
          expect(r.night.coldestC.lo, `${city} ${house}`).toBeGreaterThanOrEqual(18);
        }
      }
    }
    // Without a home warm enough to be offered it, this would prove nothing.
    expect(offered).toBeGreaterThan(0);
  }, 60_000);
});
