// On a weak signal the script takes long, or never arrives: what saves a life is in the HTML itself,
// in the words the script writes and the phrases the engine may not lose.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { STRINGS } from "../src/i18n";
import { WARNINGS } from "../src/life";
import { beforeScript } from "../src/nojs";
import { LEAVE } from "../src/symptoms";

const html = beforeScript();
const table = readFileSync(new URL("../../crates/thermal/tests/instructions.rs", import.meta.url), "utf8");
const block = (lang: string) => new RegExp(`<div lang="${lang}"[^>]*>([\\s\\S]*?)</div>`).exec(html)![1]!;
const words = (part: string) => part.replace(/<[^>]*>/g, "").replaceAll("&lt;", "<").replaceAll("&amp;", "&");
// The engine's names for the warnings it has a phrase table for.
const ENGINE = { "gas-cooker": "GasCooker", "co-brazier": "Brazier", "co-indoors": "BurnsIndoors", "co-second-stove": "SecondStove", "co-water-heater": "WaterHeater" };

describe("the page before its script", () => {
  it.each(["es", "en"] as const)("says in %s what the script says, with every warning of LIFE", (lang) => {
    const said = [...block(lang).matchAll(/<p>(?!<a href="#en")([\s\S]*?)<\/p>/g)].map((m) => words(m[1]!.replace(/ <a href="https:[^>]*>[^<]*<\/a>$/, "")));
    const { emergency, monoxide } = STRINGS[lang];
    const warnings = Object.keys(WARNINGS).map((code) => WARNINGS[code]!.text[lang]);
    expect(said.slice(0, 2)).toEqual([LEAVE[lang], monoxide]);
    expect(`${said[0]} ${said[2]}`).toBe(emergency);
    expect([...said.slice(3)].sort()).toEqual(warnings.sort());
    expect(block(lang)).toContain('<a href="tel:131">131</a>');
    for (const code of Object.keys(WARNINGS)) expect(block(lang)).toContain(`href="${WARNINGS[code]!.url}"`);
  });

  // The top lines are the page's own, in no table of the engine: their words are held here.
  it("says not to seal beside anything that gives off monoxide", () => {
    for (const word of ["No selles ni aísles", "brasero", "parafina", "gas sin cañón", "calefón", "salamandra", "estufa hechiza", "chimenea abierta", "cualquier estufa sin revisar", "monóxido"]) expect(STRINGS.es.monoxide).toContain(word);
    for (const word of ["Do not seal or insulate", "brazier", "paraffin", "unflued gas", "water heater", "salamander", "home-made stove", "open fireplace", "any unchecked stove", "carbon monoxide"]) expect(STRINGS.en.monoxide).toContain(word);
  });

  it("keeps every protected phrase of the warnings it carries", () => {
    for (const name of Object.values(ENGINE)) {
      const rows = new RegExp(`Warning::${name} => \\[\\n([\\s\\S]*?)\\n    \\],`).exec(table)![1]!;
      const phrases = [...rows.matchAll(/\(\w+, "([^"]*)", "([^"]*)"\)/g)];
      expect(phrases.length, name).toBeGreaterThan(1);
      for (const [, es, en] of phrases) {
        // Without case: a sentence may carry the phrase after a comma or a colon.
        expect(words(block("es")).toLowerCase(), name).toContain(es!.toLowerCase());
        expect(words(block("en")).toLowerCase(), name).toContain(en!.toLowerCase());
      }
    }
  });
});
