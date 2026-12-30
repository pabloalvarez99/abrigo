// What protects a life never gets shorter for knowing less: for every home and every question,
// a blank answer shows at least what «I do not know» shows, and that at least what «yes» does.
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import type { FlameAnswer } from "../src/contract";
import { call, type Exports } from "../src/engine";
import { forEngine, lifeCodes, NONE, stoveMissing, unanswered, UNKNOWN, WARNINGS } from "../src/life";

type Home = { heater: string; rest: string; woodStove: string; flames: Record<string, FlameAnswer> };

/** A line that is covered by another, wider one. */
const COVERED: Record<string, string> = {
  "paraffin-light-outside": "other-paraffin-outside",
  "paraffin-refill-outside": "other-paraffin-outside",
  "co-indoors": "co-unknown",
  "co-open": "co-unknown",
};

let ask: <T>(request: unknown) => T;
beforeAll(async () => {
  const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
  ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
  ask({ v: 1, op: "climate", city: "santiago", csv: readFileSync(new URL("../../data/climate/santiago.csv", import.meta.url), "utf8") });
});

const seen = new Map<string, string[]>();
/** Every step the engine lists and every warning the page puts up or keeps one tap away. */
function shown(home: Home, usual: string): string[] {
  const key = JSON.stringify([home, usual]);
  let all = seen.get(key);
  if (all) return all;
  const told = forEngine({ ...home, measures: [] }, usual);
  const answer = ask<{ ok: boolean; steps: { id: string }[] }>({ v: 1, op: "simulate", city: "santiago", house: "timber", heats: "part", bills: [], ...told });
  expect(answer.ok, key).toBe(true);
  const f = home.flames as Parameters<typeof lifeCodes>[0] & Parameters<typeof unanswered>[0];
  // While something is unanswered the page holds every warning in its «read first» note.
  const blank = unanswered(f, home.heater, home.rest) || stoveMissing(home.heater, home.rest, home.flames["flueChecked"]!, home.woodStove);
  all = [...answer.steps.map((s) => s.id), ...lifeCodes(f, home.heater, home.woodStove, home.rest), ...(blank ? Object.keys(WARNINGS) : [])];
  seen.set(key, all);
  return all;
}

const missing = (more: string[], less: string[]) => less.filter((id) => !more.includes(id) && !(COVERED[id] && more.includes(COVERED[id])));

describe("knowing less", () => {
  it("never shows fewer life warnings", () => {
    const ANSWERS: FlameAnswer[] = ["", "unknown", "yes", "no"];
    const HEATERS = ["kerosene", "lpg", "wood", "pellet", "lpg-flued", "electric", "brazier"];
    const RESTS = ["wood", "pellet", "lpg-flued", "electric"];
    const homes: Home[] = [];
    for (const heater of ["", NONE, UNKNOWN, ...HEATERS]) {
      for (const rest of heater === NONE ? ["", UNKNOWN, ...RESTS] : [""]) {
        for (const woodStove of ["", UNKNOWN, "double", "salamander"]) {
          for (const brazier of ANSWERS) for (const otherStove of ANSWERS) for (const waterHeater of ANSWERS) for (const flueChecked of ANSWERS) {
            homes.push({ heater, rest, woodStove, flames: { brazier, otherStove, waterHeater, flueChecked, gasCooker: "no", vents: "yes", coAlarm: "yes" } });
          }
        }
      }
    }

    const counts: Record<string, number> = {};
    const wrong: string[] = [];
    const compare = (question: string, weaker: Home, stronger: Home, usual: string) => {
      const need = shown(stronger, usual);
      const lost = missing(shown(weaker, usual), need);
      // Counted when the stronger answer asks for something of its own.
      if (need.length > 2) counts[question] = (counts[question] ?? 0) + 1;
      if (lost.length) wrong.push(`${question}: ${JSON.stringify(weaker)} lacks ${lost.join(" ")} of ${JSON.stringify(stronger)}`);
    };
    for (const usual of ["kerosene", "wood"]) {
      for (const home of homes) {
        for (const q of ["brazier", "otherStove", "waterHeater", "flueChecked"]) {
          if (home.flames[q] !== "unknown") continue;
          const to = (a: FlameAnswer): Home => ({ ...home, flames: { ...home.flames, [q]: a } });
          compare(`${q} blank>=unknown`, to(""), home, usual);
          compare(`${q} unknown>=yes`, home, to("yes"), usual);
        }
        if (home.heater === UNKNOWN) {
          compare("heater blank>=unknown", { ...home, heater: "" }, home, usual);
          // A brazier as the heater contradicts «there is no brazier».
          for (const heater of HEATERS) if (heater !== "brazier" || home.flames["brazier"] !== "no") compare("heater unknown>=named", home, { ...home, heater }, usual);
        }
        if (home.heater === NONE && home.rest === UNKNOWN) {
          compare("rest blank>=unknown", { ...home, rest: "" }, home, usual);
          for (const rest of RESTS) compare("rest unknown>=named", home, { ...home, rest }, usual);
        }
      }
    }
    console.log(JSON.stringify(counts));
    expect(wrong.length, wrong.slice(0, 6).join("\n")).toBe(0);
    for (const q of ["brazier", "otherStove", "waterHeater", "flueChecked"]) {
      expect(counts[`${q} blank>=unknown`]).toBeGreaterThan(100);
      expect(counts[`${q} unknown>=yes`]).toBeGreaterThan(100);
    }
    for (const q of ["heater blank>=unknown", "heater unknown>=named", "rest blank>=unknown", "rest unknown>=named"]) expect(counts[q]).toBeGreaterThan(100);
  }, 120_000);
});
