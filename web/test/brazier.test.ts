import { existsSync, readdirSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";

const sources = ["../src/", ...readdirSync(new URL("../../crates/", import.meta.url)).map((c) => `../../crates/${c}/src/`)].flatMap((dir) => {
  const at = new URL(dir, import.meta.url);
  return (existsSync(at) ? (readdirSync(at, { recursive: true }) as string[]) : []).filter((f) => /\.(rs|ts)$/.test(f)).map((f) => readFileSync(new URL(f, at), "utf8"));
});

const texts = sources
  .flatMap((source) => source.replace(/^\s*(\/\/|\/?\*).*$/gm, "").match(/"(?:[^"\\\n]|\\.)*"|`(?:[^`\\]|\\.)*`/g) ?? [])
  .filter((t) => /brasero|brazier/i.test(t));

const forbids = /no entres a sacarlo|do not go in to move it|sin sacar(lo| nada)/gi;
const takesOut = /s[aá]c[aá]lo|s[aá]quenlo|sacarlo|sacar(lo)? el brasero|saca el brasero|take (it|the brazier) out|remove it|move it/i;
const condition = /solo si no hay alarma, síntomas ni sospecha de monóxido|only with no alarm, symptoms or suspicion of monoxide|only if there is no alarm, no symptoms and no suspicion of monoxide/i;

test("no text takes a brazier out without first ruling out alarm, symptoms and suspicion", () => {
  const sentences = texts.flatMap((t) => t.slice(1, -1).split(/(?<=\.)\s+/)).filter((s) => takesOut.test(s.replace(forbids, "")));
  expect(sentences.filter((s) => !condition.test(s))).toEqual([]);
  // The warning, the refusal and the job on the sheet, in two languages: less than that and the search went blind.
  expect(sentences.length).toBeGreaterThanOrEqual(8);
});
