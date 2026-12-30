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

// Every text the sources can say, the page's and the engine's, a sentence at a time.
const said = sources
  .flatMap((source) => source.replace(/^\s*(\/\/|\/?\*).*$/gm, "").match(/"(?:[^"\\\n]|\\.)*"|`(?:[^`\\]|\\.)*`/g) ?? [])
  .flatMap((t) => t.slice(1, -1).split(/(?<=\.)\s+|\\n/))
  .filter((s) => s.includes(" "));

/** Saying not to, a hood that takes steam out: none of these orders a fire moved. */
const ordersNothing = /no entres a sacarlo|do not go in to move it|sin sacar(lo| nada)|no te quedes a sacarla|do not stay to carry it out|saca vapor|removes steam|saco de \d+ kg/gi;
const ordersOut = /\b(s[aá]c[aáoó]\w*|saques?n?|sacar\w*|s[aá]quen\w*|retir(a|e|ar|en|alo|ala)\b|sale de la casa|take [\w ]*?out\b|move (it|the[\w ]*?) out|remove\b|leaves the house)/i;
const offAndCold = /apagad[oa] y frí[oa]|(dead|off) and cold/i;

test("every text that orders something that burns taken out says, in that sentence, off and cold", () => {
  const orders = said.filter((s) => ordersOut.test(s.replace(ordersNothing, "")));
  expect(orders.filter((s) => !offAndCold.test(s))).toEqual([]);
  // Brazier, water heater, old heater and subsidy, in two languages: fewer and the search went blind.
  expect(orders.length).toBeGreaterThanOrEqual(14);
});

test("no text waits for a brazier to be lit or hot: embers under the ash count", () => {
  // Whole texts first: «if it is lit» does not repeat the word brazier.
  const lit = texts
    .flatMap((t) => t.slice(1, -1).split(/(?<=\.)\s+|\\n/))
    .filter((s) => /est[aá] encendido|brasero (encendido|caliente|tibio)|if it is lit|brazier is lit|(hot|warm) brazier/i.test(s));
  expect(lit.filter((s) => !/brasas|embers/i.test(s))).toEqual([]);
  expect(lit.length).toBeGreaterThanOrEqual(8);
});
