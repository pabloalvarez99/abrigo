import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { STRINGS } from "../src/i18n";
import { BRAZIER_OUT, LEAVE_BRAZIER, LEAVE_NOW, LIFE, lifeLines, OPEN_STOVE, ORDER_OUT, TRAPPED, CANNOT_LEAVE, brings, lifeCodes, WARNINGS } from "../src/life";
import { LEAVE, STAY_OUT, SYMPTOMS } from "../src/symptoms";

test("whoever names a symptom says one thing, and it starts by leaving", () => {
  const texts = (["es", "en"] as const).flatMap((lang) =>
    [...Object.values(STRINGS[lang]), ...Object.values(WARNINGS).map((w) => w.text[lang]), OPEN_STOVE.text[lang]].map((text) => ({ lang, text })),
  );
  const named = texts.filter(({ text }) => /mareo|dizz/i.test(text));
  for (const { lang, text } of named) expect(text).toContain(SYMPTOMS[lang]);
  expect(named.length).toBeGreaterThan(8);
});

test("the alarm alone is reason to leave, and nobody goes back in until told", () => {
  expect(SYMPTOMS.es).toMatch(/^Si suena el detector de monóxido, o si alguien .*No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise\.$/);
  expect(SYMPTOMS.en).toMatch(/^If the carbon monoxide alarm sounds, or if anyone .*Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it\.$/);
});

test("fainting, not waking up or a mere suspicion are reason enough to leave", () => {
  expect(SYMPTOMS.es).toMatch(/no despierta, se desmaya.*sospechas que hay monóxido aunque nadie se sienta mal/);
  expect(SYMPTOMS.en).toMatch(/not wake up, passes out.*suspect carbon monoxide even though nobody feels ill/);
});

test("a lit brazier is left where it is, even with nobody ill", () => {
  expect(LIFE["co-brazier"]!.text.es).toMatch(/salgan todos aunque nadie se sienta mal.*\(132\): no entres a sacarlo, ni vuelvas cuando se enfríe, hasta que Bomberos lo autorice\. Si ya estaba apagado y frío, sácalo/);
  expect(LIFE["co-brazier"]!.text.en).toMatch(/everyone get out even if nobody feels ill.*\(132\): do not go in to move it, nor go back once it has cooled, until the fire brigade says you may\. If already dead and cold, take it out/);
  for (const [lang, move] of [["es", /saca el brasero|sácalo/i], ["en", /take the brazier out|take it out/i]] as const) {
    const text = LIFE["co-brazier"]!.text[lang];
    expect(text.startsWith(SYMPTOMS[lang]), text).toBe(true);
    expect(text.search(move)).toBeGreaterThan(SYMPTOMS[lang].length);
  }
});

test("airing while cooking never means the hood beside a lit stove", () => {
  expect(LIFE["gas-cooker"]!.text.es).toMatch(/ventila abriendo una ventana.*una chimenea.*no uses la campana ni un extractor/);
  expect(LIFE["gas-cooker"]!.text.en).toMatch(/opening a window.*a fireplace.*do not use the cooker hood or an extractor fan/);
});

test("whoever named an open stove is told not to sleep with it on, with no condition", () => {
  expect(OPEN_STOVE.text.es).toContain("a la pieza. No duermas con ella encendida.");
  expect(OPEN_STOVE.text.en).toContain("into the room. Do not sleep with it on.");
});

test("the page says the symptoms once, first, and loses no word of any warning", () => {
  for (const lang of ["es", "en"] as const) {
    const lines = lifeLines(["co-indoors", "co-brazier", "co-second-stove"], lang).map((l) => l.text);
    expect(lines.slice(2, 4)).toEqual([LEAVE[lang], STAY_OUT[lang]]);
    expect(lines.filter((text) => text.includes(LEAVE[lang]) || text.includes(STAY_OUT[lang]))).toEqual(lines.slice(2, 4));
    for (const code of Object.keys(WARNINGS)) {
      const said = lifeLines([code], lang).filter((l) => ![BRAZIER_OUT, ORDER_OUT, TRAPPED].includes(l.code)).map((l) => l.text);
      expect(said.join(" ").split(" ").sort()).toEqual(WARNINGS[code]!.text[lang].split(" ").sort());
      // Longer than this did not fit on a phone's screen.
      for (const text of said) expect(text.length, `${lang} ${code}`).toBeLessThan(440);
    }
  }
});

test("a brazier is met with one short order: out, for embers, alarm or symptoms, and both numbers", () => {
  for (const lang of ["es", "en"] as const) {
    const [first, under, second] = lifeLines(["co-brazier"], lang);
    expect(under).toEqual({ code: TRAPPED, text: CANNOT_LEAVE[lang] });
    expect(first).toEqual({ code: BRAZIER_OUT, text: LEAVE_BRAZIER[lang] });
    expect(second!.text).toBe(LEAVE[lang]);
    expect(first!.text).toMatch(/131.*132/);
    expect(first!.text).toMatch(/^Brasas o brasero tibio.*alarma.*malestar.*salgan todos ya.*sin sacar nada|^Embers or a warm brazier.*alarm.*anyone ill.*everyone out now.*take nothing/);
    expect(first!.text.length).toBeLessThan(170);
    expect(lifeLines(["co-indoors"], lang)[2]!.text).toBe(LEAVE[lang]);
  }
});

test("the first order has every reason to leave, and a suspicion alone is one", () => {
  for (const [lang, reason] of [["es", /sospecha de monóxido: salgan todos ya/], ["en", /suspicion of monoxide: everyone out now/]] as const) {
    const [first] = lifeLines(["co-indoors", "co-brazier"], lang);
    expect(first!.text).toMatch(reason);
    expect(first!.text).toContain("131");
  }
  expect(LIFE["gas-cooker"]!.text.es).toContain("ventila abriendo una ventana solo si no hay alarma, síntomas ni sospecha de monóxido.");
  expect(LIFE["gas-cooker"]!.text.en).toContain("opening a window only if there is no alarm, no symptoms and no suspicion of monoxide.");
});

test("a cold brazier is taken out only with no alarm, no symptoms and no suspicion", () => {
  expect(LIFE["co-brazier"]!.text.es).toContain("Si ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido. No lo uses más adentro.");
  expect(LIFE["co-brazier"]!.text.en).toContain("If already dead and cold, take it out only with no alarm, symptoms or suspicion of monoxide. Use it indoors no more.");
});

test("a second stove that burns pellets is asked about and warned about by name", () => {
  expect(STRINGS.es.otherStove).toContain("a pellet");
  expect(STRINGS.en.otherStove).toContain("pellet");
  expect(LIFE["co-second-stove"]!.text.es).toContain("leña o pellet");
  expect(LIFE["co-second-stove"]!.text.en).toContain("wood or pellet");
});

test("airing a second stove never comes before leaving a house with carbon monoxide", () => {
  for (const [lang, air] of [["es", "ventila mientras"], ["en", "air the room"]] as const) {
    const text = LIFE["co-second-stove"]!.text[lang];
    expect(text.startsWith(SYMPTOMS[lang]), text).toBe(true);
    expect(text.indexOf(air)).toBeGreaterThan(SYMPTOMS[lang].length);
    // Read by itself, with the symptoms above the screen, it still says when it does not hold.
    expect(lifeLines(["co-second-stove"], lang).at(-1)!.text).toMatch(/^(Si no hay alarma, síntomas ni sospecha|If there is no alarm, no symptoms and no suspicion)/);
  }
});

test("whatever is warned about, the first line is a short order to leave with its number", () => {
  for (const lang of ["es", "en"] as const) {
    for (const code of Object.keys(WARNINGS).filter((c) => c !== "co-brazier")) {
      expect(lifeLines([code], lang)[0], code).toEqual({ code: ORDER_OUT, text: LEAVE_NOW[lang] });
    }
    // The stove nobody checked is a warning with no code of its own.
    expect(lifeLines([], lang, true)).toEqual([{ code: ORDER_OUT, text: LEAVE_NOW[lang] }, { code: TRAPPED, text: CANNOT_LEAVE[lang] }]);
    expect(lifeLines([], lang)).toEqual([]);
    expect(LEAVE_NOW[lang]).toMatch(/(salgan todos|everyone out).*131/);
    expect(LEAVE_NOW[lang].length).toBeLessThan(LEAVE_BRAZIER[lang].length);
  }
});

test("a free step that says to get out says so before anything else", () => {
  const rust = readFileSync(new URL("../../crates/thermal/src/safety.rs", import.meta.url), "utf8");
  const steps = [...rust.matchAll(/: Step = Step \{[^}]*?text_es: "([^"]*)",\s*text_en: "([^"]*)"/g)].flatMap((m) => [m[1]!, m[2]!]);
  const leaving = steps.filter((text) => /salgan todos|everyone get out/i.test(text));
  for (const text of leaving) expect(text).toMatch(/^(Si suena|If the (carbon monoxide )?alarm sounds)/);
  expect(leaving.length).toBeGreaterThanOrEqual(8);
});

test("the long order tells whoever cannot get out to call 132 from where they are, before anything to do once out", () => {
  expect(LEAVE.es).toContain("salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está.");
  expect(LEAVE.en).toContain("everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are.");
});

test("right under every order, whoever cannot get out calls 132 now, and nobody goes back without the fire brigade", () => {
  for (const code of Object.keys(WARNINGS)) {
    expect(lifeLines([code], "es")[1]!.text).toMatch(/^¿No puedes salir\? Llama ya al 132 desde donde estás\. No vuelvan hasta que Bomberos lo autorice\.$/);
    expect(lifeLines([code], "en")[1]!.text).toMatch(/^Cannot get out\? Call 132 now from where you are\. Do not go back until the fire brigade says you may\.$/);
  }
});

test("an answer brings the warnings into view when it has one up that a calm answer would not", () => {
  const calm = { brazier: "no", otherStove: "no", waterHeater: "no", gasCooker: "no", flueChecked: "" } as const;
  const home = { flames: calm, heater: "no", woodStove: "", rest: "" };
  // Wood after «none of those», then «I do not know» at the drawing: the open stove's warning stays up.
  expect(brings("woodStove", { ...home, rest: "wood", woodStove: "unknown" })).toBe(true);
  expect(brings("rest", { ...home, rest: "wood" })).toBe(true);
  expect(brings("rest", { ...home, rest: "kerosene" })).toBe(true);
  expect(brings("heater", { ...home, heater: "wood" })).toBe(true);
  expect(brings("woodStove", { ...home, heater: "wood", woodStove: "double" })).toBe(false);
  expect(brings("heater", { ...home, heater: "electric", flames: { ...calm, brazier: "yes" } })).toBe(false);
  expect(brings("brazier", { ...home, flames: { ...calm, brazier: "no" } })).toBe(false);
  expect(brings("coAlarm", { ...home, rest: "kerosene" })).toBe(false);
  // Whatever the home, an answer with a warning of its own up is never left off the screen.
  for (const question of ["brazier", "otherStove", "waterHeater", "gasCooker"] as const) {
    for (const answer of ["yes", "unknown"] as const) {
      const marked = { ...home, flames: { ...calm, [question]: answer } };
      expect(lifeCodes(marked.flames, "no").length).toBeGreaterThan(0);
      expect(brings(question, marked), `${question}=${answer}`).toBe(true);
    }
  }
});
