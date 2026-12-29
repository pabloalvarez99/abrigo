// Brings the built page to one of the scenes in protective-texts.mjs, in one language.
import { sleep } from "./cdp.mjs";

export function waiter(run) {
  return async (expression) => {
    // At most 15 s. Callers must treat `false` as a failure.
    for (let i = 0; i < 150; i++) {
      if (await run(expression)) return true;
      await sleep(100);
    }
    return false;
  };
}

/**
 * The ranking has been worked out and its cards are up. `#ranking` may still say something (a tie,
 * or that a question is unanswered), so only the «working it out» text means not yet.
 */
export const RANKED = `!document.querySelector("#top").hidden && !/Calculando qué conviene primero|Working out what pays off first/.test(document.querySelector("#ranking").textContent)`;

/** Waits for the ranking and for every one of `sentences` to be in the page. `false` is a failure. */
export function shown(run, sentences) {
  return waiter(run)(`${JSON.stringify(sentences)}.every((s) => document.querySelector("#app").textContent.replace(/\\s+/g, " ").includes(s)) && ${RANKED}`);
}

export async function arrive({ send, run }, url, lang, scene) {
  await send("Page.navigate", { url: "about:blank" });
  await send("Page.navigate", { url });
  // The loading screen has the fire questions too: wait for the page itself.
  if (!(await waiter(run)("!!document.querySelector('select[name=city]')"))) throw new Error("the page never showed its questions");
  await run(`if (document.documentElement.lang !== "${lang}") document.querySelector("#lang").click()`);
  await run(`{
    const set = (selector, value) => { const e = document.querySelector(selector); e.value = value; e.dispatchEvent(new Event("change")); };
    const scene = ${JSON.stringify(scene)};
    if (scene.city) set("select[name=city]", scene.city);
    // A scene that answers the fire questions answers this one too; "no" keeps the city's usual heater.
    if (scene.heater || scene.flames) set("select[name=heater]", scene.heater ?? "no");
    // «None of those» names no heater: the scene says what does.
    if ((scene.flames && !scene.heater) || scene.heater === "no") set("select[name=rest]", scene.rest ?? (scene.city === "santiago" ? "electric" : "wood"));
    // And that the stove is a closed one an installer has checked.
    if (scene.flames) {
      document.querySelector("input[name=woodStove][value=" + (scene.woodStove ?? "double") + "]").click();
      set("select[name=flueChecked]", scene.flames.flueChecked ?? "yes");
    }
    for (const [flame, answer] of Object.entries(scene.flames ?? {})) set("select[name=" + flame + "]", answer);
    for (const id of scene.tick ?? []) document.querySelector("input[value=" + id + "]").click();
    if (scene.bill) set("input[data-month='7']", scene.bill);
  }`);
}
