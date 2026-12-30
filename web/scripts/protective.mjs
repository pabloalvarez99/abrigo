// node scripts/protective.mjs: every text in protective-texts.mjs, in Spanish and English, on a phone and on
// a desktop, is on screen and no lower than what it warns about. `[phone|desktop] [es|en]` narrows the run.
import { browser, serve } from "./cdp.mjs";
import { note } from "./gate.mjs";
import { scenes, texts } from "./protective-texts.mjs";
import { arrive, RANKED, waiter } from "./scene.mjs";

// Runs in the page. Positions are those of the page as it opens, unscrolled.
const inspect = `(entry, say) => {
  const norm = (s) => s.replace(/\\s+/g, " ");
  const holding = [...document.querySelectorAll("#app *:not(#sheet, #sheet *)")].filter((e) => norm(e.textContent).includes(say));
  const el = holding.find((e) => !holding.some((o) => o !== e && e.contains(o)));
  if (!el) return ["is missing"];
  const problems = [];
  scrollTo(0, 0);
  const about = document.querySelector(entry.about);
  const block = el.closest("#life, #air, #now, .measure, .fires, #notes, .caveat") ?? el;
  if (!about) problems.push("has nothing to be above: " + entry.about);
  else if (block.getBoundingClientRect().top > about.getBoundingClientRect().top + 1)
    problems.push("starts below what it warns about");
  // At the bottom of the screen: on a phone the house stays stuck at the top.
  el.scrollIntoView({ block: "end" });
  const box = el.getClientRects()[0];
  if (!box || box.width < 100 || box.height < 12 || !el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) problems.push("is not visible");
  else {
    const hit = document.elementFromPoint(box.left + Math.min(box.width / 2, 60), box.top + 8);
    if (!hit || !(el.contains(hit) || hit.contains(el))) problems.push("is covered by " + (hit ? hit.tagName + "#" + hit.id + "." + hit.getAttribute("class") : "nothing: off the screen") + " (box " + Math.round(box.top) + " to " + Math.round(box.bottom) + " of " + innerHeight + ")");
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
    const until = waiter(run);
    for (const [name, scene] of Object.entries(scenes)) {
      const here = texts.filter((t) => t.scene === name);
      const started = Date.now();
      await arrive({ send, run }, url, lang, scene);
      // Wait for every text of the scene and for the ranked cards.
      const absent = `${JSON.stringify(here.map((t) => [t.id, t[lang]]))}.filter(([, s]) => !document.querySelector("#app").textContent.replace(/\\s+/g, " ").includes(s)).map(([id]) => id)`;
      const ready = await until(`${absent}.length === 0 && ${RANKED}`);
      console.log(`${screen} ${lang} ${name}: ${Date.now() - started} ms${ready ? "" : " TIMED OUT"}`);
      if (!ready) failures.push(`${screen} ${lang} scene ${name} never arrived: ${JSON.stringify(await run(`({ missing: ${absent}, ranked: ${RANKED}, ranking: document.querySelector("#ranking").textContent })`))}`);
      const look = async (entry, when) => {
        checked++;
        if (entry.sheet) {
          // As printed. The engine's warnings carry some of the same words: the paragraph must start with them.
          await send("Emulation.setEmulatedMedia", { media: "print" });
          const printed = await run(`[...document.querySelectorAll("#sheet p b")].some((b) => b.textContent.startsWith(${JSON.stringify(entry[lang])}) && b.checkVisibility())`);
          await send("Emulation.setEmulatedMedia", { media: "" });
          if (!printed) failures.push(`${screen} ${lang} ${entry.id} is not on the printed sheet${when}`);
          return;
        }
        for (const problem of await run(`(${inspect})(${JSON.stringify(entry)}, ${JSON.stringify(entry[lang])})`)) failures.push(`${screen} ${lang} ${entry.id} ${problem}${when}`);
      };
      for (const entry of here.filter((t) => t.leads)) await look(entry, " (before opening anything)");
      for (const id of scene.refused ?? []) {
        checked++;
        const advised = await run(`(()=>{const c=document.querySelector('.measure[data-id="${id}"]');const name=c.querySelector('[id^=name-]').textContent;
          return !c.querySelector('[data-why]').textContent || !!c.closest('#top') && !c.classList.contains('refused') || [...document.querySelectorAll('#sheet li')].some((li)=>li.textContent.startsWith(name))})()`);
        if (advised) failures.push(`${screen} ${lang} ${name}: ${id} is advised`);
      }
      await run("for (const d of document.querySelectorAll('details')) d.open = true");
      // Looked at with every fold open. `unoffered`: a card that covers, or takes out a flame nobody
      // named. `offered`: what must be there once answered, or a card hidden for good would pass.
      for (const [ids, wanted] of [[scene.unoffered ?? [], false], [scene.offered ?? [], true]]) {
        for (const id of ids) {
          checked++;
          const shown = await run(`!!document.querySelector('.measure[data-id="${id}"]')?.checkVisibility()`);
          if (shown !== wanted) failures.push(`${screen} ${lang} ${name}: ${id} is ${shown ? "offered" : "not offered"}`);
        }
      }
      for (const entry of here) await look(entry, "");
    }
    close();
  }
}
await stop();
// A filter that matches no screen or language must not read as a pass.
if (!checked) failures.push("nothing was checked");
// A narrowed run is one group of the whole: the gate adds the groups up.
note(["web-protective", [onlyScreen, onlyLang].filter(Boolean).join("-")].filter(Boolean).join("/"), checked);
console.log(failures.length ? `protective texts: FAILED\n${failures.join("\n")}` : `protective texts: ok (${texts.length} texts, ${checked} checks)`);
process.exit(failures.length ? 1 : 0);
