// What protects a life never gets shorter for knowing less. Which warnings and steps a home gets
// depends on its answers, never on its climate: every home is compared with the pure functions, and
// the engine is run only on a sample that holds every pair of answers. The steps themselves are
// compared over every home in crates/thermal/tests/life_rule.rs.
import { readFileSync } from "node:fs";
import { beforeAll, describe, expect, it } from "vitest";
import type { FlameAnswer } from "../src/contract";
import { call, type Exports } from "../src/engine";
import { forEngine, lifeCodes, NONE, stoveMissing, unanswered, UNKNOWN, WARNINGS } from "../src/life";

type Home = { heater: string; rest: string; woodStove: string; flames: Record<string, FlameAnswer> };

const ANSWERS: FlameAnswer[] = ["", "unknown", "yes", "no"];
const QUESTIONS = ["brazier", "otherStove", "waterHeater", "flueChecked"] as const;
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
const answered = (home: Home, q: string, a: FlameAnswer): Home => ({ ...home, flames: { ...home.flames, [q]: a } });

describe("knowing less, over every home", () => {
  /** A line that is covered by another, wider one. */
  const COVERED: Record<string, string> = { "co-indoors": "co-unknown", "co-open": "co-unknown" };
  /** The fire each warning speaks of. The «read first» note holds them all, answered «no» included. */
  const FIRE: Record<string, string> = { "co-brazier": "brazier", "co-water-heater": "waterHeater", "co-second-stove": "otherStove", "gas-cooker": "gasCooker" };
  const shown = (home: Home): string[] => {
    const f = home.flames as Parameters<typeof lifeCodes>[0] & Parameters<typeof unanswered>[0];
    // While something is unanswered the page holds every warning in its «read first» note.
    const blank = unanswered(f, home.heater, home.rest) || stoveMissing(home.heater, home.rest, home.flames["flueChecked"]!, home.woodStove);
    return [...lifeCodes(f, home.heater, home.woodStove, home.rest), ...(blank ? Object.keys(WARNINGS) : [])];
  };

  it("never shows fewer life warnings", () => {
    let compared = 0;
    const wrong: string[] = [];
    const compare = (weaker: Home, stronger: Home) => {
      compared++;
      const more = shown(weaker);
      const ruledOut = (id: string) => !!FIRE[id] && weaker.flames[FIRE[id]] === "no" && stronger.flames[FIRE[id]] === "no";
      const lost = shown(stronger).filter((id) => !ruledOut(id) && !more.includes(id) && !(COVERED[id] && more.includes(COVERED[id])));
      if (lost.length) wrong.push(`${JSON.stringify(weaker)} lacks ${lost.join(" ")} of ${JSON.stringify(stronger)}`);
    };
    for (const home of homes) {
      for (const q of QUESTIONS) {
        if (home.flames[q] !== "unknown") continue;
        // With «electricity» the flue is asked about only once one was spoken of: blank, it is hidden.
        if (q !== "flueChecked" || home.heater !== NONE || home.rest !== "electric") compare(answered(home, q, ""), home);
        compare(home, answered(home, q, "yes"));
      }
      if (home.heater === UNKNOWN) {
        compare({ ...home, heater: "" }, home);
        // A brazier as the heater contradicts «there is no brazier».
        for (const heater of HEATERS) if (heater !== "brazier" || home.flames["brazier"] !== "no") compare(home, { ...home, heater });
      }
      if (home.heater === NONE && home.rest === UNKNOWN) {
        compare({ ...home, rest: "" }, home);
        for (const rest of RESTS) compare(home, { ...home, rest });
      }
    }
    expect(wrong.length, wrong.slice(0, 6).join("\n")).toBe(0);
    expect([homes.length, compared]).toEqual([15360, 43520]);
  });

  it("tells the engine of a blank answer what it tells it of «I do not know», or more care", () => {
    let compared = 0;
    for (const usual of ["kerosene", "wood"]) {
      const told = (home: Home) => forEngine({ ...home, measures: [] as string[] }, usual);
      for (const home of homes) {
        const said = told(home);
        const here = `${usual} ${JSON.stringify(home)}`;
        // What a heater nobody named, or «then what?» left blank, does to the flue.
        const flueUnsaid = !home.heater || (home.heater === NONE && !RESTS.includes(home.rest));
        for (const q of QUESTIONS) {
          const flue = q === "flueChecked";
          const sent = flue && home.heater === "electric" ? undefined : flue && flueUnsaid ? "unknown" : home.flames[q] || (flue && home.heater === NONE && home.rest === "electric" ? undefined : "unknown");
          expect(said.flames[q], `${q} ${here}`).toBe(sent);
          compared++;
        }
        expect(said.heaterSaid, here).toBe(!!home.heater);
        for (const q of QUESTIONS) {
          if (home.flames[q] !== "unknown") continue;
          const blank = told(answered(home, q, ""));
          // «Electricity» after «none of those» asks about a stove only once a flue was spoken of.
          if (q === "flueChecked" && home.heater === NONE && home.rest === "electric") continue;
          // Something left blank also takes back the vents and the alarm.
          expect(blank, `${q} ${here}`).toEqual({ ...said, flames: { ...said.flames, vents: blank.flames["vents"], coAlarm: blank.flames["coAlarm"] } });
          expect([blank.flames["vents"], blank.flames["coAlarm"]], here).toEqual(q === "flueChecked" ? [said.flames["vents"], said.flames["coAlarm"]] : ["unknown", "unknown"]);
          compared++;
        }
        if (home.heater === NONE && home.rest === UNKNOWN) {
          const blank = told({ ...home, rest: "" });
          expect([blank.heater, blank.woodStove, blank.flames["flueChecked"]], here).toEqual([said.heater, said.woodStove, said.flames["flueChecked"]]);
          compared++;
        }
      }
    }
    expect(compared).toBe(155_136);
  });
});

describe("the steps the engine lists", () => {
  let steps: (home: Home) => string[];
  beforeAll(async () => {
    const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
    const ask = <T>(request: unknown) => call(instance.exports as unknown as Exports, request) as T;
    ask({ v: 1, op: "climate", city: "santiago", csv: readFileSync(new URL("../../data/climate/santiago.csv", import.meta.url), "utf8") });
    steps = (home) => {
      const answer = ask<{ ok: boolean; steps: { id: string }[] }>({ v: 1, op: "simulate", city: "santiago", house: "timber", heats: "part", bills: [], ...forEngine({ ...home, measures: [] }, "kerosene") });
      expect(answer.ok, JSON.stringify(home)).toBe(true);
      return answer.steps.map((s) => s.id);
    };
  });

  it("says never a brazier while that question is blank", () => {
    const home: Home = { heater: "electric", rest: "", woodStove: "", flames: { brazier: "", otherStove: "no", waterHeater: "no", flueChecked: "", gasCooker: "no", vents: "yes", coAlarm: "yes" } };
    expect(steps(home)).toContain("room-no-brazier");
  });

  it("holds what each pair of answers calls for", () => {
    const answers = (h: Home) => [`${h.heater}/${h.rest}`, h.woodStove, ...QUESTIONS.map((q) => h.flames[q]!)];
    const pairs = (h: Home) => answers(h).flatMap((a, i, all) => all.slice(i + 1).map((b, j) => `${i}=${a} ${i + j + 1}=${b}`));
    const held = homes.map((home) => ({ home, pairs: pairs(home) }));
    const missing = new Set(held.flatMap((h) => h.pairs));
    const all = missing.size;
    const sample: Home[] = [];
    // The home that holds the most pairs not yet held, the first of them: the same sample every run.
    while (missing.size) {
      let best = held[0]!;
      let most = 0;
      for (const one of held) {
        const n = one.pairs.filter((p) => missing.has(p)).length;
        if (n > most) [best, most] = [one, n];
      }
      sample.push(best.home);
      for (const p of best.pairs) missing.delete(p);
    }

    for (const home of sample) {
      const has = steps(home);
      const f = home.flames;
      const h = home.heater === NONE ? home.rest : home.heater;
      const here = JSON.stringify(home);
      const need = ["room-air-others", "room-no-drying"];
      if (f["brazier"] !== "no" || h === "brazier") need.push("room-no-brazier");
      if (f["waterHeater"] !== "no") need.push("water-heater-room");
      if (f["otherStove"] !== "no") need.push("no-bedroom", "air-while-on", "yearly-service", h === "kerosene" ? "paraffin-light-outside" : "other-paraffin-outside");
      if (!home.heater || home.heater === UNKNOWN) need.push("other-paraffin-outside", "no-bedroom", "air-while-on", "blue-flame", "yearly-service");
      if (h === "kerosene") need.push("paraffin-light-outside", "paraffin-refill-outside", "no-bedroom", "air-while-on");
      if (h === "lpg") need.push("blue-flame", "no-bedroom", "air-while-on");
      // A stove with a flue that nobody has said was checked.
      const unsaid = home.heater === NONE && !RESTS.includes(home.rest);
      if (unsaid || (["wood", "pellet", "lpg-flued"].includes(h) && f["flueChecked"] !== "yes")) need.push("yearly-service");
      expect(need.filter((id) => !has.includes(id)), here).toEqual([]);
    }
    expect([all, sample.length]).toEqual([460, 60]);
  }, 60_000);
});
