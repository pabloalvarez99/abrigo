// The line of the builder's sheet that sends the old heater out of the house, for every home.
import { readFileSync } from "node:fs";
import { expect, it } from "vitest";
import { ANSWERS, RESTS } from "../src/contract";
import { call, type Exports } from "../src/engine";
import { NONE, UNKNOWN } from "../src/life";
import { REPLACES, retireLine } from "../src/sheet";

const { instance } = await WebAssembly.instantiate(readFileSync(new URL("../src/generated/engine.wasm", import.meta.url)));
const { measures } = call(instance.exports as unknown as Exports, { v: 1, op: "catalog" }) as { measures: { id: string; name: { es: string; en: string } }[] };

const HEATERS = ["", NONE, UNKNOWN, "wood", "lpg", "kerosene", "electric", "pellet", "lpg-flued", "brazier"];
const SAID = [...ANSWERS, ""] as const;
const OTHER = ["wood", "lpg", "kerosene", "electric", "pellet", "lpg-flued"];

it("never sends the old heater out with no condition, and a brazier only in the words of its own job", () => {
  const job = measures.find((m) => m.id === "remove-brazier")!.name;
  const wrong = new Set<string>();
  let lines = 0;
  for (const heater of HEATERS) {
    for (const rest of heater === NONE ? ["", ...RESTS] : [""]) {
      for (const brazier of SAID) for (const otherStove of SAID) for (const work of REPLACES) for (const lang of ["es", "en"] as const) {
        lines++;
        const h = heater === NONE ? rest : heater;
        const line = retireLine(lang, heater, rest, { brazier, otherStove }, job[lang]);
        const first = line.split(/(?<=\.)\s+/)[0]!;
        const mayBeBrazier = h === "brazier" || (!OTHER.includes(h) && brazier !== "no");
        if (mayBeBrazier ? !first.startsWith(job[lang]) : !/(apagada y fría|off and cold)/.test(first)) wrong.add(`${lang} ${heater}/${rest}/${brazier}/${otherStove}/${work}: ${line}`);
      }
    }
  }
  expect([...wrong].slice(0, 5)).toEqual([]);
  expect(lines).toBeGreaterThan(1000);
});
