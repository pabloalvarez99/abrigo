// node scripts/life.mjs: a warning a life depends on goes up in the same instant as the answer, with the
// engine at work, when it fails, when it never answers and when its file does not load.
import { readdirSync, renameSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { browser, serve, sleep } from "./cdp.mjs";

let server = await serve();
const failures = [];
const set = (name, value) => `(()=>{const s=document.querySelector('select[name=${name}]');s.value='${value}';s.dispatchEvent(new Event('change'))})()`;
// Each answer and the words that must be up, read in the same turn as the change.
const cases = [["brazier", "yes", /brasero|brazier/i], ["otherStove", "yes", /otra estufa|another gas/i], ["waterHeater", "yes", /calefón|water heater/i], ["heater", "kerosene", /bota los gases|vents its gases/i], ["heater", "lpg", /bota los gases|vents its gases/i], ["heater", "brazier", /bota los gases[\s\S]*SENAPRED|vents its gases[\s\S]*SENAPRED/i], ["heater", "unknown", /no sabes qué estufa|do not know which/i]];

// A stand-in for the engine's worker; the real one cannot be blocked from the page's side.
const stand = (answer) => `window.Worker = class { postMessage() { ${answer} } terminate() {} };`;
const engines = {
  working: { ready: "!!document.querySelector('#top .measure')?.offsetParent" },
  failing: { instead: stand("setTimeout(() => this.onerror?.(), 0);"), ready: "!!document.querySelector('#retry')" },
  silent: { instead: stand(""), ready: "!!document.querySelector('.fires select')" },
  // The real worker, served without the engine's file. Last: it restarts the server.
  missing: { noFile: true, ready: "!!document.querySelector('#retry')" },
};

const assets = fileURLToPath(new URL("../dist/assets/", import.meta.url));
for (const [engine, { instead, ready, noFile }] of Object.entries(engines)) {
  const blocked = engine !== "working";
  let hidden = null;
  if (noFile) {
    await server.stop();
    const names = readdirSync(assets).filter((n) => n.endsWith(".wasm"));
    if (names.length !== 1) throw new Error(`one engine file expected, found ${names.length}`);
    hidden = assets + names[0];
    renameSync(hidden, `${hidden}.away`);
    server = await serve();
  }
  const { send, run, close, errors } = await browser();
  await send("Emulation.setDeviceMetricsOverride", { width: 360, height: 780, deviceScaleFactor: 1, mobile: true });
  await send("Page.enable");
  if (instead) await send("Page.addScriptToEvaluateOnNewDocument", { source: instead });
  await send("Page.navigate", { url: server.url });
  for (let i = 0; i < 200 && !(await run(ready)); i++) await sleep(100);
  // Without this the run would prove nothing.
  if (!(await run(ready))) failures.push(`engine ${engine}: the page never got ready`);
  if (blocked && (await run("!!document.querySelector('.measure')"))) failures.push(`engine ${engine}: it was still used`);
  // Nothing about fire comes answered, and a calm note says what to read meanwhile, on paper too.
  const note = `(()=>{const e=document.querySelector('#unasked');const shown=(s)=>[...e.querySelectorAll(s)].some((x)=>x.checkVisibility());
    return {text:e.textContent,height:e.getBoundingClientRect().height,paper:shown('.onpaper a[href*=senapred]'),
    chosen:['brazier','otherStove','gasCooker','waterHeater','heater'].map((n)=>document.querySelector('select[name='+n+']').value).join('')}})()`;
  for (const words of [/Aún no nos dices[\s\S]*brasero|You have not told us[\s\S]*brazier/, null]) {
    const at = await run(note);
    if (at.chosen !== "") failures.push(`engine ${engine}: a fire question came answered (${at.chosen})`);
    if (words && (!words.test(at.text) || !at.height)) failures.push(`engine ${engine}: no note about the unanswered questions`);
    await send("Emulation.setEmulatedMedia", { media: "print" });
    if (!(await run(note)).paper) failures.push(`engine ${engine}: the printed page lacks the warnings`);
    await send("Emulation.setEmulatedMedia", { media: "screen" });
    // The other language says it too.
    const before = await run("document.querySelector('#unasked p').textContent");
    await run("document.querySelector('#lang').click()");
    for (let i = 0; i < 100 && !(await run("!!document.querySelector('#unasked p')")); i++) await sleep(100);
    if ((await run("document.querySelector('#unasked p')?.textContent")) === before) failures.push(`engine ${engine}: the note did not change language`);
  }
  // Old answers kept by the browser, in storage or in the form itself, do not come back.
  await run("try{localStorage.setItem('abrigo',JSON.stringify({brazier:'no',heater:'electric'}))}catch{};document.querySelector('select[name=brazier]').value='no'");
  await send("Page.reload");
  await sleep(500);
  for (let i = 0; i < 200 && !(await run(ready)); i++) await sleep(100);
  if ((await run(note)).chosen !== "") failures.push(`engine ${engine}: an old answer came back`);
  for (const name of ["brazier", "otherStove", "gasCooker", "waterHeater"]) await run(set(name, "no"));
  if (!(await run(note)).height) failures.push(`engine ${engine}: the note left with the heater unanswered`);
  await run(set("heater", "no"));
  if ((await run(note)).text !== "") failures.push(`engine ${engine}: the note stayed with everything answered`);
  for (const [name, value, words] of cases) {
    const seen = await run(`(()=>{${set(name, value)};const e=document.querySelector('#life');scrollTo(0,0);return {text:e.textContent,top:e.getBoundingClientRect().top,height:e.getBoundingClientRect().height}})()`);
    if (!words.test(seen?.text ?? "") || !seen.height) failures.push(`engine ${engine}: ${name}=${value} showed nothing at once`);
    // On the first screen of a phone, not below it.
    else if (seen.top > 780 / 2) failures.push(`engine ${engine}: ${name}=${value} is at ${Math.round(seen.top)} px`);
    if (name !== "heater") await run(set(name, "no"));
    else await run(set(name, blocked ? "" : "electric"));
  }
  if (!blocked) {
    // With an unknown heater the figures still come, and say what they assume.
    await run(set("heater", "unknown"));
    const said = "/parafina|paraffin/i.test(document.querySelector('#notes').textContent)";
    for (let i = 0; i < 600 && !(await run(said)); i++) await sleep(100);
    if (!(await run(said))) failures.push("engine working: an unknown heater gave no figures that say what they assume");
    await run(set("heater", "electric"));
  }
  if (await run("document.querySelector('#life').textContent !== ''")) failures.push(`engine ${engine}: a warning stayed after taking the answer back`);
  // A file that did not load is what is being tried; anything else is a fault.
  if (!noFile) failures.push(...errors);
  close();
  if (hidden) renameSync(`${hidden}.away`, hidden);
}
await server.stop();
console.log(failures.length ? `life warnings: FAILED\n${failures.join("\n")}` : "life warnings: ok");
process.exit(failures.length ? 1 : 0);
