// Airing is for a day with nothing wrong: whoever suspects carbon monoxide gets out, and does not
// stay to open windows. Every text of the page and of the engine that asks for air says so.
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";

const sources = ["../src/", ...readdirSync(new URL("../../crates/", import.meta.url)).map((c) => `../../crates/${c}/src/`)].flatMap((dir) => {
  const at = new URL(dir, import.meta.url);
  return (existsSync(at) ? (readdirSync(at, { recursive: true }) as string[]) : []).filter((f) => /\.(rs|ts)$/.test(f)).map((f) => readFileSync(new URL(f, at), "utf8"));
});

const texts = sources.flatMap((source) => source.replace(/^\s*(\/\/|\/?\*).*$/gm, "").match(/"(?:[^"\\\n]|\\.)*"|`(?:[^`\\]|\\.)*`/g) ?? []);

const forbids = /ni a ventilar|or to air the place/gi;
// Fitting permanent vents is a job on the house, not something to do right now.
const vents = /rejillas permanentes|permanent vents/i;
const airs = /\bventila(r|n)?(?![a-záéíóú])|\bventilate\b|\babr\w+ (una |las )?ventanas?|ventana( un poco)? abierta|entr(e|ar) aire|buena ventilación|\bair (it|the|out|daily)\b|\blet air in\b|\bopen\w* (a )?windows?|window (slightly )?open|good ventilation/i;
const condition = /si no hay alarma, síntomas ni sospecha de monóxido|if there is no alarm, no symptoms and no suspicion of monoxide/i;

test("no text asks for air without first ruling out alarm, symptoms and suspicion", () => {
  const sentences = texts.flatMap((t) => t.slice(1, -1).split(/(?<=\.)\s+|\\n/)).filter((s) => airs.test(s.replace(forbids, "")) && !vents.test(s));
  expect(sentences.filter((s) => !condition.test(s))).toEqual([]);
  // In two languages, the page's copies included: fewer and the search went blind.
  expect(sentences.length).toBeGreaterThanOrEqual(26);
});
