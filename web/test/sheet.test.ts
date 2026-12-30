import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { call, type Exports } from "../src/engine";
import { checkFlueBefore } from "../src/sheet";

const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
ask({ v: 1, op: "climate", city: "concepcion", csv: readFileSync(new URL("../../data/climate/concepcion.csv", import.meta.url), "utf8") });

it("the builder's sheet asks for the new stove and its flue to be checked before the house is closed", () => {
  const flames = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no", vents: "yes", coAlarm: "yes" };
  const plan = (heater: string) =>
    ask<{ applied: string[]; warnings: { code: string }[] }>({ v: 1, op: "simulate", city: "concepcion", house: "timber", heater: "kerosene", heats: "part", flames, bills: [], measures: [heater, "co-alarm", "ventilation", "ceiling-insulation"] });
  const flued = plan("flued-heater");
  expect(flued.applied).toContain("ceiling-insulation");
  expect(flued.applied.filter((m) => checkFlueBefore(m, flued.warnings))).toEqual(["ceiling-insulation"]);
  // With no flue left there is nothing to check.
  const electric = plan("electric-heater");
  expect(electric.applied.filter((m) => checkFlueBefore(m, electric.warnings))).toEqual([]);
});
