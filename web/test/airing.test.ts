// Airing is for a day with nothing wrong. Each list that may ask for air says so once, above it,
// unless the order to leave already stands there. A permanent air inlet never waits for anything.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { dayLineFor, lifeLines, FIRST_LINE, WARNINGS } from "../src/life";
import { DAY_ONLY } from "../src/symptoms";

const read = (path: string) => readFileSync(new URL(path, import.meta.url), "utf8");
const sources = ["../src/", ...readdirSync(new URL("../../crates/", import.meta.url)).map((c) => `../../crates/${c}/src/`)].flatMap((dir) => {
  const at = new URL(dir, import.meta.url);
  return (existsSync(at) ? (readdirSync(at, { recursive: true }) as string[]) : []).filter((f) => /\.(rs|ts)$/.test(f)).map((f) => read(dir + f));
});
const sentences = sources
  .flatMap((source) => source.replace(/^\s*(\/\/|\/?\*).*$/gm, "").match(/"(?:[^"\\\n]|\\.)*"|`(?:[^`\\]|\\.)*`/g) ?? [])
  .flatMap((t) => t.slice(1, -1).split(/(?<=\.)\s+|\\n/));

const inlet = /rejillas?( de ventilación)? permanentes|permanent (air )?vents|air inlet|entrada de aire|deja entrar aire|\blet air in\b(?! while)/i;
const condition = /si no hay|solo si|sin alarma|if there is no|only if|only with no/i;

test("no permanent air inlet waits for a condition", () => {
  const inlets = sentences.filter((s) => inlet.test(s));
  expect(inlets.filter((s) => condition.test(s))).toEqual([]);
  // Fewer than these and the search went blind.
  expect(inlets.length).toBeGreaterThanOrEqual(12);
});

test("the line for a normal day sends everyone out, with both numbers", () => {
  expect(DAY_ONLY).toEqual({
    es: "Esto es para un día normal. Con alarma, síntomas o sospecha de monóxido no te quedes a ventilar: salgan todos ya y, afuera, llamen al 131 y 132.",
    en: "This is for a normal day. With an alarm, symptoms or any suspicion of monoxide, do not stay to air the house: everyone out now and, outside, call 131 and 132.",
  });
});

test("the warnings have that line or the order to leave above them, never both", () => {
  const codes = Object.keys(WARNINGS);
  const some = Array.from({ length: 2 ** codes.length }, (_, bits) => codes.filter((_, i) => bits & (1 << i)));
  for (const set of some) {
    const leaves = lifeLines(set, "es").some((l) => l.code === FIRST_LINE);
    expect(dayLineFor(set), set.join()).toBe(set.length > 0 && !leaves);
  }
  expect(dayLineFor(["gas-cooker"])).toBe(true);
});

test("each list of the page puts the line, or the order to leave, before its advice", () => {
  const main = read("../src/main.ts");
  expect(main).toMatch(/dayLineFor\(which\) \? day : ""\) \+ lifeLines\(which, lang\)/);
  expect(main).toContain('<h3>${t("today")}</h3>${day}${tonight.map');
  expect(main).toContain('<p class="sos">${t("emergency")}</p>${worst ? say(worst) : ""}');
  const [ill, dangers] = [main.indexOf('<p>${t("ill")}</p>'), main.indexOf('w.severity === "danger"')];
  expect(ill).toBeGreaterThan(0);
  expect(ill).toBeLessThan(dangers);
});

test("the free steps do not say the line again right under the same one", () => {
  expect(read("../src/style.css")).toContain("#life:has(> .day) + #unasked:empty + #now .day { display: none; }");
});
