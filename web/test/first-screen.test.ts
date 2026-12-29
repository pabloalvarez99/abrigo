// On a weak signal the script takes long, or never arrives: what saves a life is in the HTML itself,
// in the words the script writes and the phrases the engine may not lose.
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { STRINGS } from "../src/i18n";
import { LIFE } from "../src/life";

const html = readFileSync(new URL("../index.html", import.meta.url), "utf8");
const table = readFileSync(new URL("../../crates/thermal/tests/instructions.rs", import.meta.url), "utf8");
const block = (lang: string) => new RegExp(`<div lang="${lang}">([\\s\\S]*?)</div>`).exec(html)![1]!;
const words = (part: string) => part.replace(/<[^>]*>/g, "").replaceAll("&lt;", "<").replaceAll("&amp;", "&");
const WARNINGS = { "co-brazier": "Brazier", "co-indoors": "BurnsIndoors", "co-second-stove": "SecondStove", "co-water-heater": "WaterHeater" };

describe("the page before its script", () => {
  it.each(["es", "en"] as const)("says in %s what the script says", (lang) => {
    const said = [...block(lang).matchAll(/<p>([\s\S]*?)<\/p>/g)].map((m) => words(m[1]!.replace(/ <a href="https:[^>]*>[^<]*<\/a>$/, "")));
    const { emergency, flueFirst, monoxide } = STRINGS[lang];
    expect(said).toEqual([emergency, flueFirst, monoxide, ...Object.keys(WARNINGS).map((code) => LIFE[code]!.text[lang])]);
    expect(block(lang)).toContain('<a href="tel:131">131</a>');
    for (const code of Object.keys(WARNINGS)) expect(block(lang)).toContain(`href="${LIFE[code]!.url}"`);
  });

  it("keeps every protected phrase of the warnings it carries", () => {
    for (const name of Object.values(WARNINGS)) {
      const rows = new RegExp(`Warning::${name} => \\[\\n([\\s\\S]*?)\\n    \\],`).exec(table)![1]!;
      const phrases = [...rows.matchAll(/\(\w+, "([^"]*)", "([^"]*)"\)/g)];
      expect(phrases.length, name).toBeGreaterThan(1);
      for (const [, es, en] of phrases) {
        expect(words(block("es")), name).toContain(es);
        expect(words(block("en")), name).toContain(en);
      }
    }
  });
});
