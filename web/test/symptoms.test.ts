import { expect, test } from "vitest";
import { STRINGS } from "../src/i18n";
import { OPEN_STOVE, WARNINGS } from "../src/life";
import { SYMPTOMS } from "../src/symptoms";

test("whoever names a symptom says one thing, and it starts by leaving", () => {
  const texts = (["es", "en"] as const).flatMap((lang) =>
    [...Object.values(STRINGS[lang]), ...Object.values(WARNINGS).map((w) => w.text[lang]), OPEN_STOVE.text[lang]].map((text) => ({ lang, text })),
  );
  const named = texts.filter(({ text }) => /mareo|dizz/i.test(text));
  for (const { lang, text } of named) expect(text).toContain(SYMPTOMS[lang]);
  expect(named.length).toBeGreaterThan(8);
});
