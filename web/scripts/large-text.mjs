// node scripts/large-text.mjs: a 320 px screen, text at 200 % and a wide font: in every scene, in both
// languages, nothing may make the page scroll sideways. After `npm run build`.
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";
import { scenes, texts } from "./protective-texts.mjs";
import { arrive, shown } from "./scene.mjs";

const width = 320;
// Some systems' own font is narrow enough to hide an overflow that another reader gets.
const widen = `{
  const style = document.createElement("style");
  style.textContent = '* { font-family: "DejaVu Sans", Verdana, monospace !important }';
  document.head.append(style);
}`;

const { url, stop } = await serve();
const failures = [];
let checked = 0;
for (const lang of ["es", "en"]) {
  const page = await browser();
  const { send, run, close } = page;
  await send("Page.enable");
  await send("Page.setFontSizes", { fontSizes: { standard: 32 } });
  await send("Emulation.setDeviceMetricsOverride", { width, height: 640, deviceScaleFactor: 1, mobile: false });
  for (const [name, scene] of Object.entries(scenes)) {
    const started = Date.now();
    await arrive(page, url, lang, scene);
    // Measure the scene itself, not the page on its way to it.
    const ready = await shown(run, texts.filter((t) => t.scene === name).map((t) => t[lang]));
    console.log(`${lang} ${name}: ${Date.now() - started} ms${ready ? "" : " TIMED OUT"}`);
    if (!ready) failures.push(`${lang} scene ${name}: its texts and ranked cards never came up`);
    await run(widen);
    await run("for (const d of document.querySelectorAll('details')) d.open = true");
    await sleep(300);
    const seen = await run(`(() => {
      const probe = document.body.appendChild(document.createElement("span"));
      probe.style.cssText = "position:absolute;white-space:nowrap;font-size:100px";
      probe.textContent = "abcdefghijklmnopqrstuvwxyz";
      const alphabet = probe.offsetWidth;
      probe.remove();
      return {
        alphabet,
        font: parseFloat(getComputedStyle(document.documentElement).fontSize),
        page: document.documentElement.scrollWidth,
        // The line for a normal day: whole, and below the order to leave at the top, which it cannot push down.
        days: [...document.querySelectorAll(".day")].filter((e) => !e.closest("details, .onpaper") && e.checkVisibility()).map((e) => ({
          whole: e.scrollHeight <= e.clientHeight + 1 && e.scrollWidth <= e.clientWidth + 1,
          below: !!(document.querySelector("header .ill").compareDocumentPosition(e) & Node.DOCUMENT_POSITION_FOLLOWING),
          height: Math.round(e.getBoundingClientRect().height),
        })),
        out: [...document.querySelectorAll("#app *")].filter((e) => !e.closest("svg") && e.getBoundingClientRect().right > ${width}.5)
          .slice(0, 4).map((e) => e.tagName + (e.id ? "#" + e.id : e.className ? "." + e.className : "")),
      };
    })()`);
    checked++;
    // Without these two the run would prove nothing.
    if (seen.font < 32) failures.push(`${lang} ${name}: text was not enlarged (${seen.font} px)`);
    if (seen.alphabet < 1400) failures.push(`${lang} ${name}: no wide font here (alphabet ${seen.alphabet} px at 100 px)`);
    if (name === "asArrived" && !seen.days.length) failures.push(`${lang} ${name}: no line for a normal day`);
    if (seen.days.length > 1) failures.push(`${lang} ${name}: the line for a normal day is said twice`);
    for (const day of seen.days) if (!day.whole || !day.below) failures.push(`${lang} ${name}: the line for a normal day is ${day.whole ? "above the order to leave" : "cut"}`);
    if (seen.days.length) console.log(`${lang} ${name}: the line for a normal day is ${seen.days.map((d) => d.height).join(" and ")} px of 640`);
    if (seen.page > width) failures.push(`${lang} ${name}: page is ${seen.page} px wide in ${width}: ${seen.out.join(" ")}`);
  }
  close();
}
await stop();
if (!checked) failures.push("nothing was checked");
note("web-large-text", checked);
console.log(failures.length ? `large text: FAILED\n${failures.join("\n")}` : `large text: ok (${checked} screens)`);
process.exit(failures.length ? 1 : 0);
