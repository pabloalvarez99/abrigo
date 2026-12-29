// node scripts/life.mjs: a warning a life depends on goes up in the same instant as the answer, with the
// engine at work, when it fails and when it never answers.
import { browser, serve, sleep } from "./cdp.mjs";

const { url, stop } = await serve();
const failures = [];
const set = (name, value) => `(()=>{const s=document.querySelector('select[name=${name}]');s.value='${value}';s.dispatchEvent(new Event('change'))})()`;
// Each answer and the words that must be up, read in the same turn as the change.
const cases = [["brazier", "yes", /brasero|brazier/i], ["otherStove", "yes", /otra estufa|another gas/i], ["waterHeater", "yes", /calefón|water heater/i], ["heater", "kerosene", /bota los gases|vents its gases/i], ["heater", "lpg", /bota los gases|vents its gases/i], ["heater", "brazier", /bota los gases|vents its gases/i]];

// A stand-in for the engine's worker; the real one cannot be blocked from the page's side.
const stand = (answer) => `window.Worker = class { postMessage() { ${answer} } terminate() {} };`;
const engines = {
  working: { ready: "!!document.querySelector('#top .measure')?.offsetParent" },
  failing: { instead: stand("setTimeout(() => this.onerror?.(), 0);"), ready: "!!document.querySelector('#retry')" },
  silent: { instead: stand(""), ready: "!!document.querySelector('.fires select')" },
};

for (const [engine, { instead, ready }] of Object.entries(engines)) {
  const blocked = engine !== "working";
  const { send, run, close, errors } = await browser();
  await send("Emulation.setDeviceMetricsOverride", { width: 360, height: 780, deviceScaleFactor: 1, mobile: true });
  await send("Page.enable");
  if (instead) await send("Page.addScriptToEvaluateOnNewDocument", { source: instead });
  await send("Page.navigate", { url });
  for (let i = 0; i < 200 && !(await run(ready)); i++) await sleep(100);
  // Without this the run would prove nothing.
  if (!(await run(ready))) failures.push(`engine ${engine}: the page never got ready`);
  if (blocked && (await run("!!document.querySelector('.measure')"))) failures.push(`engine ${engine}: it was still used`);
  for (const [name, value, words] of cases) {
    const seen = await run(`(()=>{${set(name, value)};const e=document.querySelector('#life');scrollTo(0,0);return {text:e.textContent,top:e.getBoundingClientRect().top,height:e.getBoundingClientRect().height}})()`);
    if (!words.test(seen?.text ?? "") || !seen.height) failures.push(`engine ${engine}: ${name}=${value} showed nothing at once`);
    // On the first screen of a phone, not below it.
    else if (seen.top > 780 / 2) failures.push(`engine ${engine}: ${name}=${value} is at ${Math.round(seen.top)} px`);
    if (name !== "heater") await run(set(name, "no"));
    else await run(set(name, blocked ? "" : "electric"));
  }
  if (await run("document.querySelector('#life').textContent !== ''")) failures.push(`engine ${engine}: a warning stayed after taking the answer back`);
  failures.push(...errors);
  close();
}
await stop();
console.log(failures.length ? `life warnings: FAILED\n${failures.join("\n")}` : "life warnings: ok");
process.exit(failures.length ? 1 : 0);
