import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { call, type Exports } from "../src/engine";
import { STOVES } from "../src/contract";
import { STRINGS } from "../src/i18n";
import { flueBlocks, forEngine, LIFE, lifeCodes, OPEN, OPEN_STOVE, saidAlready, stoveMissing, unanswered, UNKNOWN, UNKNOWN_STOVE, UNVENTED } from "../src/life";

const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
ask({ v: 1, op: "climate", city: "concepcion", csv: readFileSync(new URL("../../data/climate/concepcion.csv", import.meta.url), "utf8") });

const all = { brazier: "yes", otherStove: "yes", gasCooker: "yes", waterHeater: "yes", vents: "no", coAlarm: "no" } as const;

const quiet = { brazier: "no", otherStove: "no", waterHeater: "no" } as const;

describe("warnings shown without the engine", () => {
  it("say what the engine says, word for word", () => {
    const { warnings } = ask<{ warnings: { code: string; url: string; text: { es: string; en: string } }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: "kerosene", heats: "part", flames: all, bills: [], measures: [] });
    for (const [code, ours] of Object.entries(LIFE)) {
      const theirs = warnings.find((w) => w.code === code)!;
      expect({ url: theirs.url, text: theirs.text }, code).toEqual(ours);
    }
    expect(Object.keys(LIFE).sort()).toEqual(lifeCodes(all, "kerosene").sort());
  });

  it("say the open stove's own words for it, not the paraffin ones", () => {
    const { warnings } = ask<{ warnings: { code: string; url: string; text: { es: string; en: string } }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: "wood", woodStove: "fireplace", heats: "part", flames: all, bills: [], measures: [] });
    const theirs = warnings.find((w) => w.code === "co-indoors")!;
    expect({ url: theirs.url, text: theirs.text }).toEqual(OPEN_STOVE);
    for (const stove of OPEN) for (const heater of ["", "wood"]) expect(lifeCodes(quiet, heater, stove), stove).toContain("co-open");
    // A drawing left behind does not speak for a paraffin heater.
    for (const heater of ["kerosene", "lpg", "brazier"]) expect(lifeCodes(quiet, heater, "fireplace"), heater).not.toContain("co-open");
    // Wood with no stove picked counts as open; nothing marked at all says nothing.
    for (const stove of ["", UNKNOWN]) expect(lifeCodes(quiet, "wood", stove), stove).toEqual(["co-open"]);
    expect(lifeCodes(quiet, "", "")).toEqual([]);
    expect(saidAlready(["co-open"], "wood", "")).toContain("co-indoors");
  });

  it("count an unknown heater as fire, and seal nothing around it", () => {
    const none = { brazier: "no", otherStove: "no", waterHeater: "no" } as const;
    expect(lifeCodes(none, UNKNOWN)).toEqual(["co-unknown"]);
    const told = forEngine({ heater: UNKNOWN, rest: "", flames: none, measures: [] }, "electric").heater;
    expect(told).toBe(UNKNOWN);
    // The engine's own warning for it says what the line up top says.
    const { warnings } = ask<{ warnings: { code: string; text: { es: string; en: string } }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: told, heats: "part", flames: { ...all, ...none }, bills: [], measures: [] });
    expect(warnings.find((w) => w.code === "co-indoors")!.text).toEqual(UNKNOWN_STOVE.text);
    const { blocked } = ask<{ blocked: { measure: string }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: told, heats: "part", flames: { ...all, ...none }, bills: [], measures: ["ceiling-insulation"] });
    expect(blocked.map((b) => b.measure)).toContain("ceiling-insulation");
  });

  it("say to take a brazier out when it is what heats the home", () => {
    expect(lifeCodes({ brazier: "no", otherStove: "no", waterHeater: "no" }, "brazier")).toEqual(["co-brazier"]);
    expect(saidAlready(["co-brazier"], "brazier", "")).toContain("co-indoors");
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
      expect(lifeCodes(none, "wood", stove).includes("co-open"), stove).toBe(OPEN.includes(stove));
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

  it("ask for the drawing, and seal nothing, when a flue was spoken of on the way to «electricity»", () => {
    const flames = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no", vents: "yes", coAlarm: "yes" } as const;
    const told = (flueChecked: "" | "yes" | "no" | "unknown", woodStove: string) =>
      forEngine({ heater: "no", rest: "electric", woodStove, flames: { ...flames, flueChecked }, measures: [] as string[] }, "wood");
    for (const answer of ["yes", "no", "unknown"] as const) {
      expect(stoveMissing("no", "electric", answer, "")).toBe(true);
      expect(told(answer, "").woodStove).toBe(UNKNOWN);
      expect(told(answer, "").flames.vents).toBe("unknown");
    }
    expect(told("yes", "certified").flames.vents).toBe("yes");
    expect(stoveMissing("no", "electric", "", "")).toBe(false);
    expect(told("", "").flames.vents).toBe("yes");
  });

  it("say at once that an unchecked flue closes nothing", () => {
    for (const heater of ["", "no", "wood", "pellet", "lpg-flued", UNKNOWN]) for (const answer of ["no", "unknown"] as const) expect(flueBlocks(answer, heater), heater).toBe(true);
    for (const heater of ["electric", "kerosene", "lpg", "brazier"]) expect(flueBlocks("no", heater), heater).toBe(false);
    for (const answer of ["", "yes"] as const) expect(flueBlocks(answer, "wood")).toBe(false);
  });
});
