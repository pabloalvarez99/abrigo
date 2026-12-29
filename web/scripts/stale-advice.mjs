// node scripts/stale-advice.mjs: when the figures cannot be computed, no advice worked out for the previous
// answers stays on screen or printable. Written by the datos role.
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";
const { url, stop } = await serve();
const { send, run, close, errors } = await browser();
await send("Network.enable");
await send("Network.setBypassServiceWorker", { bypass: true });
await send("Page.navigate", { url });
const until = async (e) => { for (let i = 0; i < 300; i++) { if (await run(e)) return true; await sleep(100); } return false; };
const set = (name, value) => run(`(()=>{const s=document.querySelector('select[name=${name}]');s.value='${value}';s.dispatchEvent(new Event('change'))})()`);
await until("!!document.querySelector('#top .measure')");
for (const [n, v] of [["brazier","no"],["otherStove","no"],["gasCooker","no"],["waterHeater","no"],["heater","electric"]]) await set(n, v);
await sleep(2000);
await run(`(()=>{for (const id of ['ventilation','ceiling-insulation']) { const b=document.querySelector('input[value="'+id+'"]'); b.checked=true; b.dispatchEvent(new Event('change')); }})()`);
await until("document.querySelectorAll('#sheet li').length>=2");
const look = `(()=>({sheet:[...document.querySelectorAll('#sheet li')].map(l=>l.textContent.split(':')[0]), print:!document.querySelector('#print').disabled, brazier:/brazier|brasero/i.test(document.querySelector('#air').textContent), sheetWarns:/brazier|brasero/i.test(document.querySelector('#sheet').textContent), retry:!!document.querySelector('#retry'), shown:[...document.querySelectorAll('#top, #rest, #now .now')].filter(e=>e.offsetParent).length}))()`;
const before = await run(look);
console.log("before", JSON.stringify(before));
// While it calculates: looked at in the same turn as the change, before the engine can answer.
const onScreen = `[...document.querySelectorAll('#top .measure, #rest .measure, #now .now, #notes p, #sheet li, #temps span')].filter(e=>e.offsetParent).length`;
const during = await run(`(()=>{const s=document.querySelector('select[name=city]');s.value='temuco';s.dispatchEvent(new Event('change'));return {shown:${onScreen}, print:!document.querySelector('#print').disabled}})()`);
console.log("during", JSON.stringify(during));
const back = await until("!!document.querySelector('#top .measure')?.offsetParent");
await send("Network.setBlockedURLs", { urls: ["*.csv*"] });
await set("city", "coyhaique");
console.log("city blocked", await until("!!document.querySelector('#retry')"));
await set("brazier", "yes");
await set("heater", "kerosene");
await sleep(3000);
const after = await run(look);
console.log("after", JSON.stringify(after));
close(); await stop();
const stale = after.sheet.length > 0 || after.print || after.shown > 0;
if (during.shown || during.print || !back) errors.push("advice for the previous house stayed up while calculating");
if (errors.length) console.log(errors.join("; "));
if (!before.sheet.length) { console.log("stale advice: premise not reached"); process.exit(2); }
note("web-stale-advice", 1);
console.log(stale || errors.length ? "stale advice: FAILED" : "stale advice: ok");
process.exit(stale || errors.length ? 1 : 0);
