import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import type { Catalog, Result } from "../src/contract";
import { call, type Exports } from "../src/engine";
import { SOURCES_ES } from "../src/sources";

const file = (path: string) => readFileSync(new URL(path, import.meta.url));

describe("sources", () => {
  it("can all be said in Spanish", async () => {
    const { instance } = await WebAssembly.instantiate(file("../src/generated/engine.wasm"));
    const wasm = instance.exports as unknown as Exports;
    const catalog = call(wasm, { v: 1, op: "catalog" }) as Catalog;
    const names = new Set(catalog.sources.map((s) => s.name));
    const no = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no" };
    for (const city of catalog.cities) {
      call(wasm, { v: 1, op: "climate", city: city.id, csv: file(`../../data/climate/${city.id}.csv`).toString() });
      for (const heater of catalog.heaters) {
        for (const measure of ["electric-heater", "flued-heater", "night-curtains"]) {
          const r = call(wasm, { v: 1, op: "simulate", city: city.id, house: catalog.houses[0]!.id, heater: heater.id, flames: no, measures: [measure] }) as Result;
          for (const s of r.sources) names.add(s.name);
        }
      }
    }
    expect([...names].filter((n) => !SOURCES_ES[n])).toEqual([]);
  }, 60_000);
});
