import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { call, type Exports } from "../src/engine";
import { STOVES } from "../src/contract";
import { STRINGS } from "../src/i18n";
import { flueBlocks, forEngine, LIFE, lifeCodes, OPEN, unanswered, UNKNOWN, UNVENTED } from "../src/life";

const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
ask({ v: 1, op: "climate", city: "concepcion", csv: readFileSync(new URL("../../data/climate/concepcion.csv", import.meta.url), "utf8") });

const all = { brazier: "yes", otherStove: "yes", gasCooker: "no", waterHeater: "yes", vents: "no", coAlarm: "no" } as const;

describe("warnings shown without the engine", () => {
  it("say what the engine says, word for word", () => {
    const { warnings } = ask<{ warnings: { code: string; url: string; text: { es: string; en: string } }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: "kerosene", heats: "part", flames: all, bills: [], measures: [] });
    for (const [code, ours] of Object.entries(LIFE)) {
      const theirs = warnings.find((w) => w.code === code)!;
      expect({ url: theirs.url, text: theirs.text }, code).toEqual(ours);
    }
    expect(Object.keys(LIFE).sort()).toEqual(lifeCodes(all, "kerosene").sort());
  });

  it("count an unknown heater as fire, and seal nothing around it", () => {
    const none = { brazier: "no", otherStove: "no", waterHeater: "no" } as const;
    expect(lifeCodes(none, UNKNOWN)).toEqual(["co-indoors"]);
    const told = forEngine({ heater: UNKNOWN, rest: "", flames: none, measures: [] }, "electric").heater;
    expect(UNVENTED).toContain(told);
    const { blocked } = ask<{ blocked: { measure: string }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: told, heats: "part", flames: { ...all, ...none }, bills: [], measures: ["ceiling-insulation"] });
    expect(blocked.map((b) => b.measure)).toContain("ceiling-insulation");
  });

  it("say to take a brazier out when it is what heats the home", () => {
    expect(lifeCodes({ brazier: "no", otherStove: "no", waterHeater: "no" }, "brazier")).toEqual(["co-indoors", "co-brazier"]);
  });

  it("seal nothing while a fire question is unanswered", () => {
    const no = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no", vents: "yes", coAlarm: "yes", flueChecked: "yes" } as const;
    const refused = (heater: string, flames: Record<string, string>, usual: string) => {
      const told = forEngine({ heater, rest: "", woodStove: "double", flames: flames as typeof all, measures: ["remove-brazier", "remove-second-stove", "water-heater-outside", "ventilation", "co-alarm", "ceiling-insulation", "draughtproofing"] }, usual);
      const { blocked } = ask<{ blocked: { measure: string }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: told.heater, heats: "part", flames: told.flames, bills: [], measures: told.measures, woodStove: told.woodStove });
      return blocked.map((b) => b.measure).sort();
    };
    const both = ["ceiling-insulation", "draughtproofing"];
    for (const usual of ["electric", "wood", "kerosene"]) {
      expect(refused("", no, usual), usual).toEqual(both);
      for (const flame of ["brazier", "otherStove", "gasCooker", "waterHeater"]) expect(refused("electric", { ...no, [flame]: "" }, usual), flame).toEqual(both);
    }
    // A second stove said to be there, and ticked for removal, does not open the way either.
    expect(refused("", { ...no, otherStove: "yes" }, "wood")).toEqual(both);
    // And once everything is answered and nothing burns, both are on offer again.
    expect(refused("electric", no, "electric")).toEqual([]);
    expect(unanswered(no, "", "")).toBe(true);
    expect(unanswered(no, "electric", "")).toBe(false);
  });

  it("name stoves the engine knows, and warn at once for the open ones", () => {
    const none = { brazier: "no", otherStove: "no", waterHeater: "no" } as const;
    for (const stove of STOVES) {
      const r = ask<{ ok: boolean; warnings: { code: string }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: "wood", woodStove: stove, heats: "part", flames: { ...all, ...none }, bills: [], measures: [] });
      expect(r.ok, stove).toBe(true);
      expect(r.warnings.some((w) => w.code === "co-indoors"), stove).toBe(OPEN.includes(stove));
      expect(lifeCodes(none, "wood", stove).includes("co-indoors"), stove).toBe(OPEN.includes(stove));
    }
    expect(lifeCodes(none, "electric", "fireplace")).toEqual([]);
  });

  it("have, without the engine, the catalog's heaters under its own names", () => {
    const { heaters } = ask<{ heaters: { id: string; name: { es: string; en: string } }[] }>({ v: 1, op: "catalog" });
    for (const lang of ["es", "en"] as const) for (const h of heaters) expect(STRINGS[lang][`heater-${h.id}` as keyof (typeof STRINGS)["es"]], h.id).toBe(h.name[lang]);
  });

  it("know every heater that vents indoors", () => {
    const { heaters } = ask<{ heaters: { id: string; combustion: boolean; vented: boolean }[] }>({ v: 1, op: "catalog" });
    expect(heaters.filter((h) => h.combustion && !h.vented).map((h) => h.id).sort()).toEqual([...UNVENTED].sort());
  });

  it("say at once that an unchecked flue closes nothing", () => {
    for (const flued of ["wood", "pellet", "lpg-flued"]) {
      for (const answer of ["", "no", "unknown"] as const) {
        expect(flueBlocks(answer, flued, ""), flued).toBe(true);
        expect(flueBlocks(answer, "no", flued), flued).toBe(true);
      }
      expect(flueBlocks("yes", flued, "")).toBe(false);
    }
    for (const heater of ["", "no", UNKNOWN]) {
      expect(flueBlocks("no", heater, ""), heater).toBe(true);
      expect(flueBlocks("", heater, ""), heater).toBe(false);
    }
    for (const heater of ["electric", "kerosene", "lpg", "brazier"]) expect(flueBlocks("no", heater, ""), heater).toBe(false);
  });
});
