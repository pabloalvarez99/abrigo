// node scripts/warnings.mjs: every safety warning the engine raises must be visible in the built page,
// on a phone and on a desktop. The most dangerous one without opening anything.
import { readFileSync } from "node:fs";
import { browser, serve, sleep } from "./cdp.mjs";

const read = (path) => readFileSync(new URL(path, import.meta.url));
const { instance } = await WebAssembly.instantiate(read("../src/generated/engine.wasm"));
const wasm = instance.exports;
function ask(request) {
  const input = new TextEncoder().encode(JSON.stringify(request));
  const at = wasm.abrigo_alloc(input.length);
  new Uint8Array(wasm.memory.buffer, at, input.length).set(input);
  const packed = wasm.abrigo_call(at, input.length);
  wasm.abrigo_free(at, input.length);
  const [out, len] = [Number(packed >> 32n), Number(packed & 0xffffffffn)];
  const answer = JSON.parse(new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, out, len)));
  wasm.abrigo_free(out, len);
  return answer;
}
ask({ v: 1, op: "climate", city: "concepcion", csv: read("../../data/climate/concepcion.csv").toString() });

const no = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no" };
const unknown = { brazier: "unknown", otherStove: "unknown", gasCooker: "unknown", waterHeater: "unknown" };
const cases = [
  { heater: "wood", flames: unknown },
  { heater: "kerosene", flames: no },
  { heater: "lpg", flames: no },
  { heater: "electric", flames: { ...no, brazier: "yes" } },
  { heater: "electric", flames: { ...no, waterHeater: "yes", gasCooker: "yes" } },
].map((c) => {
  const answer = ask({ v: 1, op: "simulate", city: "concepcion", house: "timber", heats: "part", measures: [], bills: [], ...c });
  if (!answer.ok) throw new Error(answer.error);
  return { ...c, warnings: answer.warnings };
});
// A check that never sees a monoxide warning proves nothing.
const LEADERS = ["co-indoors", "co-brazier", "co-water-heater"];
for (const code of LEADERS) if (!cases.some((c) => c.warnings.some((w) => w.code === code))) throw new Error(`no case raises ${code}`);

// Runs in the page: is this warning really on screen once scrolled to?
const visible = `(start) => {
  const p = [...document.querySelectorAll("#air p")].find((e) => e.textContent.startsWith(start));
  if (!p) return "missing";
  p.scrollIntoView({ block: "center" });
  const box = p.getClientRects()[0];
  if (!box || box.width < 100 || box.height < 16 || !p.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return "hidden";
  const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
  return hit && p.contains(hit) ? "ok" : "covered";
}`;

const { url, stop } = await serve();
const failures = [];
for (const [screen, width, height, mobile] of [["phone", 360, 780, true], ["desktop", 1280, 860, false]]) {
  const { send, run, close } = await browser();
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile });
  await send("Page.navigate", { url });
  for (let i = 0; i < 100 && !(await run("!!document.querySelector('.fires select')")); i++) await sleep(100);
  await run("if (document.documentElement.lang !== 'es') document.querySelector('#lang').click()");
  for (const c of cases) {
    const answers = { heater: c.heater, ...c.flames };
    await run(`for (const [name, value] of Object.entries(${JSON.stringify(answers)})) {
      const s = document.querySelector("select[name=" + name + "]"); s.value = value; s.dispatchEvent(new Event("change"));
    }`);
    const texts = c.warnings.map((w) => w.text.es);
    const shown = `(() => { const t = [...document.querySelectorAll("#air p")].map((p) => p.textContent); return t.length === ${texts.length} && ${JSON.stringify(texts)}.every((s) => t.some((x) => x.startsWith(s))); })()`;
    for (let i = 0; i < 100 && !(await run(shown)); i++) await sleep(100);
    const check = async (w, when) => {
      const state = await run(`(${visible})(${JSON.stringify(w.text.es)})`);
      if (state !== "ok") failures.push(`${screen} ${c.heater} ${JSON.stringify(c.flames)}: ${w.code} ${state} ${when}`);
    };
    await run("document.querySelector('#air details')?.removeAttribute('open')");
    const leader = LEADERS.map((code) => c.warnings.find((w) => w.code === code)).find(Boolean);
    if (leader) await check(leader, "without opening the rest");
    await run("document.querySelector('#air summary')?.click()");
    for (const w of c.warnings) await check(w, "after opening the rest");
  }
  close();
}
await stop();
console.log(failures.length ? `warnings: FAILED\n${failures.join("\n")}` : `warnings: ok (${cases.length} homes, phone and desktop)`);
process.exit(failures.length ? 1 : 0);
