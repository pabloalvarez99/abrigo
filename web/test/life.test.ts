import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { call, type Exports } from "../src/engine";
import { LIFE, lifeCodes, UNVENTED } from "../src/life";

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

  it("know every heater that vents indoors", () => {
    const { heaters } = ask<{ heaters: { id: string; combustion: boolean; vented: boolean }[] }>({ v: 1, op: "catalog" });
    expect(heaters.filter((h) => h.combustion && !h.vented).map((h) => h.id).sort()).toEqual([...UNVENTED].sort());
  });
});
