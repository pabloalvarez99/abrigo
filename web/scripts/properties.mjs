// node scripts/properties.mjs (after `npm run build`): random taps, language changes and lost connections on the real
// page. Property 10: what is on screen or printable belongs to the answers on screen. PROPERTIES_SEED replays a run;
// PROPERTIES_TIMES runs more sequences. Slow: not part of the everyday suite.
import * as fc from "fast-check";
import { browser, serve, sleep } from "./cdp.mjs";

const seed = Number(process.env.PROPERTIES_SEED ?? Date.now() % 2 ** 31);
const sequences = 6 * Number(process.env.PROPERTIES_TIMES ?? 1);
const select = (name, values) => values.map((value) => ({ do: "set", name, value }));
const flames = ["brazier", "otherStove", "gasCooker", "waterHeater"].flatMap((f) => select(f, ["no", "no", "no", "yes", "unknown"]));
const more = [...select("flueChecked", ["yes", "yes", "no"]), ...select("rest", ["wood", "electric", "unknown"])];
const boxes = ["ventilation", "co-alarm", "ceiling-insulation", "draughtproofing", "wall-insulation", "electric-heater", "remove-brazier", "double-glazing"];
const action = fc.oneof(
  { weight: 4, arbitrary: fc.constantFrom(...flames) },
  { weight: 2, arbitrary: fc.constantFrom(...more) },
  { weight: 2, arbitrary: fc.constantFrom(...select("vents", ["yes", "no"]), ...select("coAlarm", ["yes", "no"])) },
  { weight: 2, arbitrary: fc.constantFrom(...select("heater", ["electric", "wood", "kerosene", "pellet"]), ...select("city", ["concepcion", "santiago", "coyhaique", "temuco"]), ...select("house", ["timber", "brick"]), ...select("heats", ["part", "all"])) },
  { weight: 4, arbitrary: fc.constantFrom(...boxes.map((id) => ({ do: "tick", id }))) },
  { weight: 1, arbitrary: fc.constantFrom({ do: "language" }, { do: "block", on: true }, { do: "block", on: false }) },
  { weight: 1, arbitrary: fc.constantFrom(0, 30_000, 90_000, 900_000).map((clp) => ({ do: "bill", clp })) },
);
const runs = await fc.sample(fc.array(action, { minLength: 6, maxLength: 14 }), { numRuns: sequences, seed });

const { url, stop } = await serve();
const { send, run, close, errors } = await browser();
await send("Network.enable");
await send("Network.setBypassServiceWorker", { bypass: true });
const until = async (e) => { for (let i = 0; i < 300; i++) { if (await run(e)) return true; await sleep(100); } return false; };
const perform = (a) => {
  if (a.do === "block") return send("Network.setBlockedURLs", { urls: a.on ? ["*.csv*"] : [] });
  if (a.do === "language") return run("document.querySelector('#lang').click()");
  if (a.do === "bill") return run(`(()=>{const i=document.querySelector('input[data-month="7"]');i.value='${a.clp || ""}';i.dispatchEvent(new Event('change'))})()`);
  if (a.do === "tick") return run(`(()=>{const b=document.querySelector('input[value="${a.id}"]');b.checked=!b.checked;b.dispatchEvent(new Event('change'))})()`);
  return run(`(()=>{const s=document.querySelector('select[name=${a.name}]');s.value='${a.value}';s.dispatchEvent(new Event('change'))})()`);
};
// What is on the page, and what the answers on the page allow.
const look = `(()=>{
  const v = (n) => document.querySelector('select[name='+n+']').value;
  const name = (id) => document.getElementById('name-'+id).textContent;
  const sheet = [...document.querySelectorAll('#sheet li')].map((l) => l.textContent.split(':')[0]);
  const has = (id) => sheet.includes(name(id));
  const closes = ['ceiling-insulation','wall-insulation','floor-insulation','double-glazing','draughtproofing'].some(has);
  const heater = has('electric-heater') || has('heat-pump') ? 'electric' : has('flued-heater') ? 'lpg-flued' : v('heater');
  const fire = heater === 'kerosene' || heater === 'lpg' || heater === 'brazier'
    || (v('brazier') !== 'no' && !has('remove-brazier'))
    || (v('otherStove') !== 'no' && !has('remove-second-stove'))
    || (v('waterHeater') !== 'no' && !has('water-heater-outside'));
  const flued = heater === 'wood' || heater === 'pellet' || heater === 'lpg-flued';
  const air = v('gasCooker') === 'no'
    ? (v('vents') === 'yes' || has('ventilation')) && (!flued || v('coAlarm') === 'yes' || has('co-alarm'))
    : v('vents') === 'yes' && v('coAlarm') === 'yes';
  const bad = [];
  const unchecked = flued && !has('flued-heater') && v('flueChecked') !== 'yes';
  if (closes && (fire || !air || unchecked)) bad.push('the sheet closes up a house the answers do not allow: ' + sheet.join(', '));
  const text = document.querySelector('#app').textContent;
  if (/-\\s?\\$|\\$\\s?-|NaN|Infinity|undefined/.test(text)) bad.push('a broken figure: ' + text.match(/.{0,40}(-\\s?\\$|\\$\\s?-|NaN|Infinity|undefined).{0,20}/)[0]);
  if (document.querySelector('#retry')) {
    const left = [...document.querySelectorAll('#top, #rest, #now .now')].filter((e) => e.offsetParent).length;
    if (sheet.length || left || !document.querySelector('#print').disabled) bad.push('advice left on screen after a failure');
  } else if (v('brazier') === 'yes' && !/brazier|brasero/i.test(document.querySelector('#air').textContent + (document.querySelector('#life')?.textContent ?? ''))) bad.push('a brazier and no warning');
  return { bad, closes, sheet: sheet.length, retry: !!document.querySelector('#retry') };
})()`;
const settled = "!!document.querySelector('#retry') || (!document.querySelector('.actions.stale') && !!document.querySelector('#money dl'))";

let failure = null, closed = 0, failed = 0, steps = 0;
for (const [n, sequence] of runs.entries()) {
  await send("Network.setBlockedURLs", { urls: [] });
  await send("Page.navigate", { url: `${url}?run=${n}` });
  await until("!!document.querySelector('#money dl')");
  // Start from a home where works are allowed, so that there is advice to go stale.
  const start = [...["brazier", "otherStove", "gasCooker", "waterHeater"].flatMap((f) => select(f, ["no"])), ...select("heater", ["electric"]), { do: "tick", id: "ventilation" }, { do: "tick", id: "ceiling-insulation" }];
  // And end by losing the weather of a city never asked for, then answering again.
  const end = [{ do: "block", on: true }, { do: "set", name: "city", value: "puerto-montt" }, ...select("brazier", ["yes"]), ...select("heater", ["kerosene"])];
  const all = [...start, ...sequence, ...end];
  for (const [i, a] of all.entries()) {
    if (i === start.length) await until("document.querySelectorAll('#sheet li').length>=2");
    await perform(a);
    // Before the new figures arrive nothing from the old ones may be printable.
    const early = a.do === "set" || a.do === "tick" || a.do === "bill" ? await run("document.querySelector('#sheet').textContent !== '' && document.querySelector('.actions.stale') !== null") : false;
    if (early) failure = "old advice printable while the new figures are on their way";
    if (i < start.length - 1) continue;
    await until(settled);
    await sleep(150);
    const seen = await run(look);
    steps++;
    closed += seen.closes ? 1 : 0;
    failed += seen.retry ? 1 : 0;
    if (seen.bad.length) failure = seen.bad.join("; ");
    if (failure || errors.length) {
      console.log(JSON.stringify({ seed, sequence: n, after: all.slice(0, i + 1) }));
      break;
    }
  }
  if (failure || errors.length) break;
}
close();
await stop();
console.log(`page properties: seed ${seed}, ${steps} states, ${closed} with works on the sheet, ${failed} after a failure`);
if (failure || errors.length) console.log(`page properties: FAILED: ${failure ?? errors[0]}`);
else if (!closed || !failed) console.log("page properties: premise not reached");
else console.log("page properties: ok");
process.exit(failure || errors.length ? 1 : closed && failed ? 0 : 2);
