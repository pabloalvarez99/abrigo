// On a weak signal the script takes long, or never arrives: what saves a life is in the HTML itself,
// in the words the script writes and the phrases the engine may not lose.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { STRINGS } from "../src/i18n";
import { LIFE } from "../src/life";
import { beforeScript } from "../src/nojs";

const html = beforeScript();
const table = readFileSync(new URL("../../crates/thermal/tests/instructions.rs", import.meta.url), "utf8");
const block = (lang: string) => new RegExp(`<div lang="${lang}">([\\s\\S]*?)</div>`).exec(html)![1]!;
const words = (part: string) => part.replace(/<[^>]*>/g, "").replaceAll("&lt;", "<").replaceAll("&amp;", "&");
const WARNINGS = { "co-brazier": "Brazier", "co-indoors": "BurnsIndoors", "co-second-stove": "SecondStove", "co-water-heater": "WaterHeater" };

describe("the page before its script", () => {
  it.each(["es", "en"] as const)("says in %s what the script says, with every warning of LIFE", (lang) => {
    const said = [...block(lang).matchAll(/<p>([\s\S]*?)<\/p>/g)].map((m) => words(m[1]!.replace(/ <a href="https:[^>]*>[^<]*<\/a>$/, "")));
    const { emergency, flueFirst, monoxide, indoorsIf } = STRINGS[lang];
    const warnings = Object.keys(LIFE).map((code) => (code === "co-indoors" ? indoorsIf : LIFE[code]!.text[lang]));
    expect(said.slice(0, 3)).toEqual([emergency, flueFirst, monoxide]);
    expect([...said.slice(3)].sort()).toEqual(warnings.sort());
    expect(block(lang)).toContain('<a href="tel:131">131</a>');
    for (const code of Object.keys(LIFE)) expect(block(lang)).toContain(`href="${LIFE[code]!.url}"`);
  });

  // The top lines are the page's own, in no table of the engine: their words are held here.
  it("names what gives off monoxide", () => {
    for (const word of ["monóxido", "brasero", "parafina", "gas", "estufa sin revisar"]) expect(STRINGS.es.monoxide).toContain(word);
    for (const word of ["Carbon monoxide", "brazier", "paraffin", "gas", "stove nobody has checked"]) expect(STRINGS.en.monoxide).toContain(word);
  });

  it("keeps every protected phrase of the warnings it carries", () => {
    for (const name of Object.values(WARNINGS)) {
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
