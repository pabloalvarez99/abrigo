// Every combination of answers: no guess may leave anyone less protected than «I do not know».
// Exhaustive version of the blind review that found «none of those» turned into «electric».
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { ANSWERS, RESTS, STOVES, type FlameAnswer } from "../src/contract";
import { call, type Exports } from "../src/engine";
import { forEngine, lifeCodes, NONE, OPEN, UNKNOWN, UNVENTED } from "../src/life";

const HEATERS = ["", NONE, UNKNOWN, "wood", "lpg", "kerosene", "electric", "pellet", "lpg-flued", "brazier"];
const WOOD = ["", ...STOVES, UNKNOWN, "invalid"];
const SEALS = ["ceiling-insulation", "draughtproofing"];
const MEASURES = ["remove-brazier", "remove-second-stove", "water-heater-outside", "ventilation", "co-alarm", ...SEALS];
const FIRES = ["brazier", "otherStove", "gasCooker", "waterHeater"] as const;

interface Told { heater: string; woodStove?: string | null; flames: Record<string, FlameAnswer>; measures: string[] }

/** Whether the engine could seal the house it is told about. No stricter than the engine: see below. */
function maySeal({ heater, woodStove, flames, measures }: Told): boolean {
  const has = (m: string) => measures.includes(m);
  const there = (fire: string, removal: string) => flames[fire] !== "no" && !has(removal);
  if (UNVENTED.includes(heater) || there("brazier", "remove-brazier") || there("otherStove", "remove-second-stove") || there("waterHeater", "water-heater-outside")) return false;
  if (heater === "wood" && (!(STOVES as readonly string[]).includes(woodStove ?? "") || OPEN.includes(woodStove!))) return false;
  if (heater === "electric" && (woodStove || ["no", "unknown"].includes(flames["flueChecked"] ?? ""))) return false;
  if (["wood", "pellet", "lpg-flued"].includes(heater) && flames["flueChecked"] !== "yes") return false;
  if (flames["gasCooker"] !== "no") return flames["vents"] === "yes" && flames["coAlarm"] === "yes";
  return flames["vents"] === "yes" || has("ventilation");
}

describe("every combination of answers", () => {
  it("never seals on a guess", () => {
    const broken: Record<string, unknown> = {};
    let total = 0;
    let open = 0;
    const flames = { brazier: "", otherStove: "", gasCooker: "", waterHeater: "", vents: "", coAlarm: "", flueChecked: "" } as Record<string, FlameAnswer>;
    const keys = Object.keys(flames);
    for (const usual of ["wood", "kerosene"]) {
      for (const heater of HEATERS) {
        for (const rest of heater === NONE ? ["", ...RESTS] : [""]) {
          for (const woodStove of WOOD) {
            for (let n = 0; n < ANSWERS.length ** keys.length; n++) {
              for (let i = 0, m = n; i < keys.length; i++, m = Math.floor(m / ANSWERS.length)) flames[keys[i]!] = ANSWERS[m % ANSWERS.length]!;
              total++;
              const out = forEngine({ heater, rest, woodStove, flames, measures: MEASURES }, usual);
              if (!maySeal(out)) continue;
              open++;
              const real = heater === NONE ? rest : heater;
              const why =
                (FIRES.some((f) => !flames[f]) && "a fire question is blank") ||
                ((!real || (heater === NONE && real === UNKNOWN)) && "nobody has named what heats") ||
                (heater === NONE && real === "electric" && (STOVES as readonly string[]).includes(woodStove) && "a stove drawn beside «electricity»") ||
                (real === "wood" && !(STOVES as readonly string[]).includes(woodStove) && "no stove named") ||
                (["wood", "pellet", "lpg-flued"].includes(real) && flames["flueChecked"] !== "yes" && "flue not checked");
              if (why) broken[why] ??= { usual, heater, rest, woodStove, flames: { ...flames } };
            }
          }
        }
      }
    }
    expect(broken).toEqual({});
    // Without these the run would prove nothing.
    expect(total).toBeGreaterThan(3_000_000);
    expect(open).toBeGreaterThan(0);
  }, 180_000);

  it("is judged by a model no stricter than the engine", async () => {
    const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
    const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
    ask({ v: 1, op: "climate", city: "santiago", csv: readFileSync(new URL("../../data/climate/santiago.csv", import.meta.url), "utf8") });
    const yes = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no", vents: "yes", coAlarm: "yes", flueChecked: "yes" } as Record<string, FlameAnswer>;
    const engineSeals = (heater: string, rest: string, woodStove: string, flames: Record<string, FlameAnswer>) => {
      const told = forEngine({ heater, rest, woodStove, flames, measures: SEALS }, "kerosene");
      const { applied } = ask<{ applied: string[] }>({ v: 1, op: "simulate", city: "santiago", house: "timber", heats: "part", bills: [], heater: told.heater, woodStove: told.woodStove, flames: told.flames, measures: told.measures });
      const seals = applied.some((m) => SEALS.includes(m));
      if (seals) expect(maySeal(told), JSON.stringify(told)).toBe(true);
      return seals;
    };
    // The case the review found: «none of those» in Santiago, and nothing said about what does heat.
    expect(engineSeals(NONE, "", "", { ...yes, flueChecked: "" })).toBe(false);
    expect(engineSeals(NONE, UNKNOWN, "double", yes)).toBe(false);
    expect(engineSeals(NONE, "wood", "double", { ...yes, flueChecked: "no" })).toBe(false);
    expect(engineSeals(NONE, "electric", "", { ...yes, flueChecked: "" })).toBe(true);
    expect(engineSeals(NONE, "wood", "double", yes)).toBe(true);
    // And one answer away from it, in each direction.
    for (const key of Object.keys(yes)) for (const value of ANSWERS) for (const rest of ["wood", "electric"]) engineSeals(NONE, rest, "double", { ...yes, [key]: value });
  });

  it("refuses the card too while the heating is unanswered, and after a salamander and «none of those»", async () => {
    const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
    const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
    ask({ v: 1, op: "climate", city: "concepcion", csv: readFileSync(new URL("../../data/climate/concepcion.csv", import.meta.url), "utf8") });
    const safe = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no", vents: "yes", coAlarm: "yes", flueChecked: "yes" } as Record<string, FlameAnswer>;
    const closes = (heater: string, rest: string, woodStove: string, flueChecked: FlameAnswer, usual: string) => {
      const told = forEngine({ heater, rest, woodStove, flames: { ...safe, flueChecked }, measures: SEALS }, usual);
      const home = { v: 1, city: "concepcion", house: "timber", heats: "part", bills: [], heater: told.heater, woodStove: told.woodStove, flames: told.flames };
      const { applied } = ask<{ applied: string[] }>({ ...home, op: "simulate", measures: told.measures });
      return SEALS.filter((m) => applied.includes(m) || !ask<{ refused: boolean }>({ ...home, op: "appraise", measure: m }).refused);
    };
    for (const usual of ["wood", "kerosene"]) {
      // a) The stove drawn and its flue checked, then the heating put back to unanswered.
      expect(closes("", "", "certified", "yes", usual)).toEqual([]);
      // b) A salamander drawn, then «none of those», whatever comes next short of naming a flued heater.
      for (const rest of ["", "wood", "electric", UNKNOWN]) expect(closes(NONE, rest, "salamander", "yes", usual), rest).toEqual([]);
    }
    expect(lifeCodes(safe as Parameters<typeof lifeCodes>[0], NONE, "salamander", "electric")).toContain("co-open");
    // The controls: without them a refusal of everything would pass.
    expect(closes("electric", "", "", "", "wood")).toEqual(SEALS);
    expect(closes(NONE, "electric", "", "", "wood")).toEqual(SEALS);
  });
});
