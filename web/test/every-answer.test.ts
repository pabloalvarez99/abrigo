// Over every answer about fire: whatever was marked, or is not known, has a warning that names it,
// and nothing says how to use what another line says to take out.
import { describe, expect, it } from "vitest";
import { ANSWERS, RESTS, STOVES } from "../src/contract";
import { lifeCodes, NONE, OPEN, saidAlready, UNKNOWN, WARNINGS } from "../src/life";

const HEATERS = ["", NONE, UNKNOWN, "wood", "lpg", "kerosene", "electric", "pellet", "lpg-flued", "brazier"];
const SAID = [...ANSWERS, ""] as const;

// The words, copied on purpose: changing them must be a decision made twice.
const NAMES = {
  es: { kerosene: "parafina", lpg: "gas sin cañón", brazier: "brasero", unknown: "no sabes qué estufa", other: "otra estufa", water: "calefón", cooker: "cocina", open: ["salamandra", "chimenea abierta", "hechiza"] },
  en: { kerosene: "Paraffin", lpg: "unflued gas", brazier: "brazier", unknown: "do not know which heater", other: "another gas", water: "water heater", cooker: "cooker", open: ["salamander", "open fireplace", "home-made"] },
};

describe("every answer about fire", () => {
  it("is named by a warning, and never told both to use and to take out", () => {
    const broken = new Set<string>();
    let homes = 0;
    for (const heater of HEATERS) {
      for (const rest of heater === NONE ? ["", ...RESTS] : [""]) {
        for (const stove of ["", ...STOVES, UNKNOWN]) {
          for (const brazier of SAID) for (const otherStove of SAID) for (const waterHeater of SAID) for (const gasCooker of SAID) {
            homes++;
            const codes = lifeCodes({ brazier, otherStove, waterHeater, gasCooker }, heater, stove, rest);
            const h = heater === NONE ? rest : heater;
            const there = (a: string) => a === "yes" || a === "unknown";
            const home = `${heater}/${rest}/${stove}/${brazier}/${otherStove}/${waterHeater}/${gasCooker}`;
            for (const lang of ["es", "en"] as const) {
              const all = codes.map((c) => WARNINGS[c]!.text[lang]).join(" ").toLowerCase();
              const n = NAMES[lang];
              const must = [
                h === "kerosene" && n.kerosene,
                h === "lpg" && n.lpg,
                (h === "brazier" || there(brazier)) && n.brazier,
                h === UNKNOWN && n.unknown,
                there(otherStove) && n.other,
                there(waterHeater) && n.water,
                there(gasCooker) && n.cooker,
                ...(h === "wood" && (OPEN.includes(stove) || !stove || stove === UNKNOWN) ? n.open : []),
              ];
              for (const word of must) if (word && !all.includes(word.toLowerCase())) broken.add(`${lang} ${word} not named: ${home}`);
            }
            // How to live with a flame must not sit beside «take the brazier out».
            if (h === "brazier" && (codes.includes("co-indoors") || !saidAlready(codes, heater, rest).includes("co-indoors"))) broken.add(`advice on using a brazier: ${home}`);
          }
        }
      }
    }
    expect([...broken].slice(0, 5)).toEqual([]);
    // Without this the run would prove nothing.
    expect(homes).toBeGreaterThan(20_000);
  }, 60_000);
});
