// node scripts/stove-route.mjs: «none of those», then «electricity or nothing». With something said
// about a flue, the stove's drawing is asked and nothing is closed until it is; with nothing said,
// nothing changes. After `npm run build`.
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";

const set = (name, value) => `(()=>{const s=document.querySelector('select[name=${name}]');s.value='${value}';s.dispatchEvent(new Event('change'))})()`;
const seen = `(()=>{
  const card = document.querySelector('.measure[data-id="ceiling-insulation"]');
  return {
    drawing: !!document.querySelector('#stove')?.checkVisibility(),
    why: card?.querySelector('[data-why]')?.textContent ?? "",
    button: !!document.querySelector('#to-stove')?.checkVisibility(),
  };
})()`;

const { url, stop } = await serve();
const failures = [];
let checked = 0;
for (const [name, flue] of [["flue said, no drawing", "yes"], ["drawing answered", "yes"], ["no flue said", ""], ["brazier and no drawing", "yes"]]) {
  const { send, run, close, errors } = await browser();
  const until = async (what) => {
    for (let i = 0; i < 200; i++) {
      if (await run(what)) return true;
      await sleep(100);
    }
    return false;
  };
  await send("Emulation.setDeviceMetricsOverride", { width: 360, height: 640, deviceScaleFactor: 1, mobile: true });
  await send("Page.navigate", { url });
  if (!(await until(`!!document.querySelector('.measure[data-id="ceiling-insulation"]')`))) failures.push(`${name}: the page never came up`);
  for (const [question, answer] of [["brazier", name === "brazier and no drawing" ? "yes" : "no"], ["otherStove", "no"], ["gasCooker", "no"], ["waterHeater", "no"]]) await run(set(question, answer));
  await run(set("heater", "wood"));
  if (flue) await run(set("flueChecked", flue));
  await run(set("heater", "no"));
  await run(set("rest", "electric"));
  checked++;
  const brazier = name === "brazier and no drawing";
  const asks = brazier || name === "flue said, no drawing";
  if (name === "drawing answered") await run("document.querySelector('input[name=woodStove][value=certified]').click()");
  const refused = `${seen}.why !== ""`;
  if (asks) {
    if (!(await until(`${seen}.why.includes("«")`))) failures.push(`${name}: the card does not say which question is missing`);
    // The missing drawing does not hide what can kill tonight.
    if (brazier && !(await until(`/(brasero|brazier)[^]*«/.test(${seen}.why) && /(brasero|brazier)[^]*«/.test(document.querySelector('#ranking').textContent)`))) failures.push(`${name}: the brazier is not named first: ${(await run(seen)).why}`);
    const now = await run(seen);
    if (!now.drawing) failures.push(`${name}: the drawing is not asked`);
    if (!now.button) failures.push(`${name}: no way to the question`);
    else {
      await run("document.querySelector('#to-stove').click()");
      if (!(await run("document.activeElement?.name === 'woodStove'"))) failures.push(`${name}: the tap does not reach the question`);
    }
  } else {
    // Refused while the answers were going in; the pass for the last one clears it.
    if (!(await until(`!(${refused})`))) failures.push(`${name}: still refused: ${(await run(seen)).why}`);
    const now = await run(seen);
    if (now.button) failures.push(`${name}: a question is said to be missing`);
    if (!flue && now.drawing) failures.push(`${name}: the drawing is asked though no flue was ever said`);
  }
  failures.push(...errors);
  close();
}
await stop();
note("web-stove-route", checked);
console.log(failures.length ? `stove route: FAILED\n${failures.join("\n")}` : `stove route: ok (${checked} cases)`);
process.exit(failures.length ? 1 : 0);
