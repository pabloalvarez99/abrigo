// node scripts/a11y.mjs: in the built page, in both themes: text contrast (WCAG AA), a name for every
// control, and checkboxes named by their measure alone.
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";

const audit = `(() => {
  const rgb = (c) => (c.match(/[\\d.]+/g) ?? []).map(Number);
  const lum = ([r, g, b]) => [r, g, b].map((v) => (v /= 255, v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4)).reduce((s, v, i) => s + v * [0.2126, 0.7152, 0.0722][i], 0);
  const behind = (el) => {
    for (let e = el; e; e = e.parentElement) {
      const c = rgb(getComputedStyle(e).backgroundColor);
      if (c.length === 3 || c[3] === 1) return c;
    }
    return [255, 255, 255];
  };
  const bad = [];
  let texts = 0;
  for (const el of document.querySelectorAll("#app *")) {
    if (el.closest("svg, option, :disabled") || !el.checkVisibility() || ![...el.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
    const style = getComputedStyle(el);
    const [hi, lo] = [lum(rgb(style.color)), lum(behind(el))].sort((a, b) => b - a);
    const ratio = (hi + 0.05) / (lo + 0.05);
    const size = parseFloat(style.fontSize);
    const large = size >= 24 || (size >= 18.66 && Number(style.fontWeight) >= 700);
    texts++;
    if (ratio < (large ? 3 : 4.5)) bad.push("contrast " + ratio.toFixed(2) + " " + el.tagName + " «" + el.textContent.trim().slice(0, 40) + "»");
  }
  for (const el of document.querySelectorAll("#app :is(input, select, button)")) {
    const by = el.getAttribute("aria-labelledby");
    const name = by ? document.getElementById(by)?.textContent : el.labels?.[0]?.textContent || el.textContent;
    if (!name?.trim()) bad.push("no name: " + el.outerHTML.slice(0, 60));
    if (el.type === "checkbox" && !by) bad.push("checkbox named by its whole card: " + el.value);
  }
  if (texts < 40) bad.push("only " + texts + " texts looked at");
  return bad;
})()`;

const { url, stop } = await serve();
const failures = [];
let schemes = 0;
for (const scheme of ["light", "dark"]) {
  const { send, run, close } = await browser();
  await send("Emulation.setDeviceMetricsOverride", { width: 1280, height: 860, deviceScaleFactor: 1, mobile: false });
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  await send("Page.navigate", { url });
  for (let i = 0; i < 200 && !(await run("!!document.querySelector('#top .measure')")); i++) await sleep(100);
  await run("for (const d of document.querySelectorAll('details')) d.open = true");
  failures.push(...(await run(audit)).map((f) => `${scheme}: ${f}`));
  schemes++;
  close();
}
await stop();
note("web-a11y", schemes);
console.log(failures.length ? `a11y: FAILED\n${failures.join("\n")}` : "a11y: ok (light and dark)");
process.exit(failures.length ? 1 : 0);
