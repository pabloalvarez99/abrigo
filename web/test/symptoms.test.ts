import { expect, test } from "vitest";
import { STRINGS } from "../src/i18n";
import { LIFE, OPEN_STOVE, WARNINGS } from "../src/life";
import { SYMPTOMS } from "../src/symptoms";

test("whoever names a symptom says one thing, and it starts by leaving", () => {
  const texts = (["es", "en"] as const).flatMap((lang) =>
    [...Object.values(STRINGS[lang]), ...Object.values(WARNINGS).map((w) => w.text[lang]), OPEN_STOVE.text[lang]].map((text) => ({ lang, text })),
  );
  const named = texts.filter(({ text }) => /mareo|dizz/i.test(text));
  for (const { lang, text } of named) expect(text).toContain(SYMPTOMS[lang]);
  expect(named.length).toBeGreaterThan(8);
});

test("the alarm alone is reason to leave, and nobody goes back in until told", () => {
  expect(SYMPTOMS.es).toMatch(/^Si suena el detector de monóxido, o si alguien .*No vuelvan a entrar hasta que los equipos de emergencia lo autoricen\.$/);
  expect(SYMPTOMS.en).toMatch(/^If the carbon monoxide alarm sounds, or if anyone .*Do not go back in until the emergency services say you may\.$/);
});

test("with a brazier lit, leaving comes before moving it", () => {
  for (const [lang, move] of [["es", /saca el brasero|sácalo/], ["en", /take the brazier out|take it out/]] as const) {
    const text = LIFE["co-brazier"]!.text[lang];
    expect(text.startsWith(SYMPTOMS[lang]), text).toBe(true);
    expect(text.search(move)).toBeGreaterThan(SYMPTOMS[lang].length);
  }
});

test("airing while cooking never means the hood beside a lit stove", () => {
  expect(LIFE["gas-cooker"]!.text.es).toMatch(/ventila abriendo una ventana.*no uses la campana/);
  expect(LIFE["gas-cooker"]!.text.en).toMatch(/opening a window.*do not use the cooker hood/);
});

test("whoever named an open stove is told not to sleep with it on, with no condition", () => {
  expect(OPEN_STOVE.text.es).toContain("a la pieza. No duermas con ella encendida.");
  expect(OPEN_STOVE.text.en).toContain("into the room. Do not sleep with it on.");
});
