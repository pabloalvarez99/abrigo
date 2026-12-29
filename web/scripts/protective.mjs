// node scripts/protective.mjs: every text in protective-texts.mjs, in Spanish and English, on a phone and on
// a desktop, is on screen and no lower than what it warns about. `[phone|desktop] [es|en]` narrows the run.
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";
import { scenes, texts } from "./protective-texts.mjs";

// Runs in the page. Positions are those of the page as it opens, unscrolled.
const inspect = `(entry, say) => {
  const norm = (s) => s.replace(/\\s+/g, " ");
  const holding = [...document.querySelectorAll("#app *:not(#sheet, #sheet *)")].filter((e) => norm(e.textContent).includes(say));
  const el = holding.find((e) => !holding.some((o) => o !== e && e.contains(o)));
  if (!el) return ["is missing"];
  const problems = [];
  scrollTo(0, 0);
  const about = document.querySelector(entry.about);
  const block = el.closest("#air, #now, .measure, .fires, #notes, .caveat") ?? el;
  if (!about) problems.push("has nothing to be above: " + entry.about);
  else if (block.getBoundingClientRect().top > about.getBoundingClientRect().top + 1)
    problems.push("starts below what it warns about");
  // At the bottom of the screen: on a phone the house stays stuck at the top.
  el.scrollIntoView({ block: "end" });
  const box = el.getClientRects()[0];
  if (!box || box.width < 100 || box.height < 12 || !el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) problems.push("is not visible");
  else {
    const hit = document.elementFromPoint(box.left + Math.min(box.width / 2, 60), box.top + 8);
    if (!hit || !(el.contains(hit) || hit.contains(el))) problems.push("is covered");
  }
  if (entry.url && ![...el.querySelectorAll("a")].some((a) => a.getAttribute("href") === entry.url)) problems.push("lost its official link " + entry.url);
  return problems;
}`;

const [onlyScreen, onlyLang] = process.argv.slice(2);
const { url, stop } = await serve();
const failures = [];
let checked = 0;
for (const [screen, width, height, mobile] of [["phone", 360, 780, true], ["desktop", 1280, 860, false]]) {
  if (onlyScreen && screen !== onlyScreen) continue;
  for (const lang of ["es", "en"].filter((l) => !onlyLang || l === onlyLang)) {
    const { send, run, close } = await browser();
    await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile });
    const until = async (expression) => {
      for (let i = 0; i < 150; i++) {
        if (await run(expression)) return true;
        await sleep(100);
      }
      return false;
    };
    for (const [name, scene] of Object.entries(scenes)) {
      const here = texts.filter((t) => t.scene === name);
      await send("Page.navigate", { url: "about:blank" });
      await send("Page.navigate", { url });
      await until("!!document.querySelector('.fires select')");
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
      // Wait for the answers and the ranking; what never shows up is then reported as missing.
      await until(`${JSON.stringify(here.map((t) => t[lang]))}.every((s) => document.querySelector("#app").textContent.replace(/\\s+/g, " ").includes(s)) && !!document.querySelector("#top .measure")`);
      const look = async (entry, when) => {
        checked++;
        for (const problem of await run(`(${inspect})(${JSON.stringify(entry)}, ${JSON.stringify(entry[lang])})`)) failures.push(`${screen} ${lang} ${entry.id} ${problem}${when}`);
      };
      for (const entry of here.filter((t) => t.leads)) await look(entry, " (before opening anything)");
      await run("for (const d of document.querySelectorAll('details')) d.open = true");
      for (const entry of here) await look(entry, "");
    }
    close();
  }
}
await stop();
// A filter that matches no screen or language must not read as a pass.
if (!checked) failures.push("nothing was checked");
note("web-protective", checked);
console.log(failures.length ? `protective texts: FAILED\n${failures.join("\n")}` : `protective texts: ok (${texts.length} texts, ${checked} checks)`);
process.exit(failures.length ? 1 : 0);
