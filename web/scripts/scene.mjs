// Brings the built page to one of the scenes in protective-texts.mjs, in one language.
import { sleep } from "./cdp.mjs";

export function waiter(run) {
  return async (expression) => {
    // The machine may be busy; this ends as soon as what is asked for is there.
    for (let i = 0; i < 600; i++) {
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
    // A scene that answers the fire questions answers this one too; "no" keeps the city's usual heater.
    if (scene.heater || scene.flames) set("select[name=heater]", scene.heater ?? "no");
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
