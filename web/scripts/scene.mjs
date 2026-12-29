// Brings the built page to one of the scenes in protective-texts.mjs, in one language.
import { sleep } from "./cdp.mjs";

export function waiter(run) {
  return async (expression) => {
    for (let i = 0; i < 150; i++) {
      if (await run(expression)) return true;
      await sleep(100);
    }
    return false;
  };
}

export async function arrive({ send, run }, url, lang, scene) {
  await send("Page.navigate", { url: "about:blank" });
  await send("Page.navigate", { url });
  await waiter(run)("!!document.querySelector('.fires select')");
  await run(`if (document.documentElement.lang !== "${lang}") document.querySelector("#lang").click()`);
  await run(`{
    const set = (selector, value) => { const e = document.querySelector(selector); e.value = value; e.dispatchEvent(new Event("change")); };
    const scene = ${JSON.stringify(scene)};
    if (scene.city) set("select[name=city]", scene.city);
    if (scene.heater) set("select[name=heater]", scene.heater);
    for (const [flame, answer] of Object.entries(scene.flames ?? {})) set("select[name=" + flame + "]", answer);
    for (const id of scene.tick ?? []) document.querySelector("input[value=" + id + "]").click();
    if (scene.bill) set("input[data-month='7']", scene.bill);
  }`);
}
