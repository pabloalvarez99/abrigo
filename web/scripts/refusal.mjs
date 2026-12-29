// node scripts/refusal.mjs <es|en>, on a phone: with every stove that has a flue and every answer about it,
// none included, an unchecked flue is said at once, and whenever the engine refuses to seal or insulate
// a line up top says so before any question. After `npm run build`.
import { browser, serve } from "./cdp.mjs";
import { note } from "./gate.mjs";
import { arrive, RANKED, waiter } from "./scene.mjs";

const STOVES = ["certified", "double", "single", "cooker", "salamander", "fireplace", "unknown"];
const homes = [...STOVES.map((stove) => ["wood", stove]), ["pellet", null], ["lpg-flued", null]];
const CARDS = ["ceiling-insulation", "draughtproofing", "wall-insulation", "floor-insulation", "double-glazing"];
const no = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no" };

const look = `(() => {
  const refused = ${JSON.stringify(CARDS)}.some((id) => document.querySelector('.measure[data-id="' + id + '"]')?.classList.contains("refused"));
  const line = document.querySelector('#life [data-code="refused"]');
  const flue = document.querySelector('#life [data-code="flue-unchecked"]');
  const first = document.querySelector("select:not([name=lang])");
  return { refused, line: !!line && line.checkVisibility(), flue: !!flue && flue.checkVisibility(),
    before: !line || !!(line.compareDocumentPosition(first) & Node.DOCUMENT_POSITION_FOLLOWING) };
})()`;

const langs = process.argv[2] ? [process.argv[2]] : ["es", "en"];
const { url, stop } = await serve();
const failures = [];
let total = 0;
for (const lang of langs) {
  let checked = 0;
  let clean = 0;
  const page = await browser();
  const { send, run, close } = page;
  await send("Emulation.setDeviceMetricsOverride", { width: 360, height: 640, deviceScaleFactor: 1, mobile: true });
  await arrive(page, url, lang, { heater: "wood", flames: no });
  await run(`for (const name of ["vents", "coAlarm"]) { const s = document.querySelector("select[name=" + name + "]"); s.value = "yes"; s.dispatchEvent(new Event("change")); }`);
  const set = (name, value) => run(`{const s=document.querySelector("select[name=${name}]");s.value="${value}";s.dispatchEvent(new Event("change"))}`);
  for (const [heater, stove] of homes) {
    await set("heater", heater);
    if (stove) await run(`document.querySelector("input[name=woodStove][value=${stove}]").click()`);
    for (const answer of ["yes", "no", "unknown", ""]) {
      await set("flueChecked", answer);
      const where = `${lang} ${heater} ${stove ?? ""} flue ${answer || "unanswered"}:`;
      if (!(await waiter(run)(RANKED))) failures.push(`${where} the ranked cards never came up`);
      const seen = await run(look);
      checked++;
      if (seen.flue !== (answer !== "yes")) failures.push(`${where} the flue rule is ${seen.flue ? "said" : "not said"}`);
      if (answer !== "yes" && !seen.refused) failures.push(`${where} the engine offers to seal`);
      if (seen.refused !== seen.line) failures.push(`${where} refused ${seen.refused}, said up top ${seen.line}`);
      if (!seen.before) failures.push(`${where} the line comes after a question`);
      if (!seen.line) clean++;
    }
  }
  // Without a home that may be sealed, a line that never leaves would pass.
  if (!clean) failures.push(`${lang}: the line never left`);
  close();
  note(`web-refusal/${lang}`, checked);
  total += checked;
}
await stop();
if (!total) failures.push("nothing was checked");
console.log(failures.length ? `refusal up top: FAILED\n${failures.join("\n")}` : `refusal up top: ok (${total} homes)`);
process.exit(failures.length ? 1 : 0);
