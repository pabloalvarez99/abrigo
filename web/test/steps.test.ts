// Free advice follows what the family said, never what the figures assume meanwhile.
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import { ANSWERS, RESTS, STOVES, type FlameAnswer } from "../src/contract";
import { call, type Exports } from "../src/engine";
import { forEngine, NONE, UNKNOWN } from "../src/life";

const HEATERS = ["", NONE, UNKNOWN, "wood", "lpg", "kerosene", "electric", "pellet", "lpg-flued", "brazier"];
const ALWAYS = ["room-air-others", "room-no-drying"];

/** What may be shown for these answers; written apart from the engine on purpose. */
function allowed(heater: string, otherStove: string, waterHeater: string): string[] {
  const other = otherStove === "yes" || otherStove === UNKNOWN;
  const water = waterHeater === "yes" || waterHeater === UNKNOWN;
  const ids = [...ALWAYS];
  if (heater === "kerosene") ids.push("paraffin-light-outside", "paraffin-refill-outside");
  if (heater !== "kerosene" && other) ids.push("other-paraffin-outside");
  if (other || ["kerosene", "lpg", UNKNOWN].includes(heater)) ids.push("no-bedroom", "air-while-on", "yearly-service");
  if (heater === "lpg") ids.push("blue-flame");
  if (water) ids.push("water-heater-room");
  return ids.sort();
}

let ask: <T>(request: unknown) => T;
beforeAll(async () => {
  const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
  ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
  for (const city of ["santiago", "concepcion"]) ask({ v: 1, op: "climate", city, csv: readFileSync(new URL(`../../data/climate/${city}.csv`, import.meta.url), "utf8") });
});

describe("free advice", () => {
  it("is only what the answers call for, with every heater and every stove", () => {
    const wrong: string[] = [];
    let runs = 0;
    for (const [city, usual] of [["santiago", "kerosene"], ["concepcion", "wood"]] as const) {
      for (const heater of HEATERS) {
        for (const rest of heater === NONE ? ["", ...RESTS] : [""]) {
          for (const woodStove of heater === "wood" || rest === "wood" ? ["", ...STOVES, UNKNOWN] : [""]) {
            // Every answer with no drawing; with one, the two ends: the drawing changes no advice.
            const answers = (woodStove ? ["no", "yes"] : ANSWERS) as readonly FlameAnswer[];
            for (const otherStove of answers) {
              for (const waterHeater of woodStove ? [otherStove] : answers) {
                const flames = { brazier: "no", otherStove, gasCooker: "no", waterHeater, vents: "yes", coAlarm: "yes", flueChecked: "yes" } as Record<string, FlameAnswer>;
                const told = forEngine({ heater, rest, woodStove, flames, measures: [] }, usual);
                const { steps } = ask<{ steps: { id: string }[] }>({ v: 1, op: "simulate", city, house: "timber", heats: "part", bills: [], heater: told.heater, woodStove: told.woodStove, flames: told.flames, said: told.said, measures: [] });
                const got = steps.map((s) => s.id).sort();
                runs++;
                const want = allowed(heater, otherStove, waterHeater);
                if (got.join() !== want.join()) wrong.push(`${city} ${heater || "(blank)"} ${rest} ${woodStove} other=${otherStove} water=${waterHeater}: ${got.join(" ")}`);
              }
            }
          }
        }
      }
    }
    expect(wrong.slice(0, 5)).toEqual([]);
    expect(runs).toBeGreaterThan(500);
  });

  it("says nothing that seals, covers or takes air away before an answer", () => {
    const flames = { brazier: "", otherStove: "", gasCooker: "", waterHeater: "", vents: "", coAlarm: "", flueChecked: "" } as Record<string, FlameAnswer>;
    const told = forEngine({ heater: "", rest: "", woodStove: "", flames, measures: [] }, "kerosene");
    const { steps } = ask<{ steps: { id: string; text: { es: string } }[] }>({ v: 1, op: "simulate", city: "santiago", house: "timber", heats: "part", bills: [], heater: told.heater, woodStove: told.woodStove, flames: told.flames, said: told.said, measures: [] });
    expect(steps.map((s) => s.id).sort()).toEqual(ALWAYS);
    for (const s of steps) expect(s.text.es).not.toMatch(/sell|tap[aeo]|cierr|cortina|brasero|parafina|estufa|calefón/i);
  });
});
