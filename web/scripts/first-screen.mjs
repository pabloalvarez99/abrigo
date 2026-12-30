// node scripts/first-screen.mjs: on a phone, with the script switched off and with script and styles
// that never finish arriving, what saves a life is on the first screen. After `npm run build`.
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";

// The first paragraphs of the block: call for help, and beside what not to seal.
const MUST = 2;
// Some systems' own font is narrow enough to pass what would not fit for another reader.
const widen = `{
  const style = document.createElement("style");
  style.textContent = '* { font-family: "DejaVu Sans", Verdana, monospace !important }';
  document.head.append(style);
}`;
const look = `(() => {
  const said = [...document.querySelectorAll('.nojs div[lang=es] p')].filter((p) => !p.querySelector('a[href="#en"]')).slice(0, ${MUST});
  const english = document.querySelector('.nojs a[href="#en"]');
  const call = document.querySelector('.nojs a[href="tel:131"]');
  return {
    found: said.length,
    low: said.map((p, i) => ({ i, bottom: Math.round(p.getBoundingClientRect().bottom), shown: p.checkVisibility() }))
      .filter((p) => !p.shown || p.bottom > innerHeight),
    call: !!call && call.getBoundingClientRect().bottom <= innerHeight,
    english: !!english && !!document.getElementById('en') && english.getBoundingClientRect().bottom <= innerHeight,
    bottom: said.map((p) => Math.round(p.getBoundingClientRect().bottom)),
    script: !!document.querySelector('header'),
  };
})()`;

const { url, stop } = await serve();
const failures = [];
let checked = 0;
for (const mode of ["off", "delayed"]) {
  const { send, run, close } = await browser();
  await send("Emulation.setDeviceMetricsOverride", { width: 360, height: 640, deviceScaleFactor: 1, mobile: true });
  if (mode === "off") await send("Emulation.setScriptExecutionDisabled", { value: true });
  // Paused and never continued: asked for, and still on the way.
  else await send("Fetch.enable", { patterns: ["*.js", "*.css", "*.wasm"].map((urlPattern) => ({ urlPattern })) });
  await send("Page.navigate", { url });
  await sleep(2000);
  await run(widen);
  const seen = await run(look);
  checked++;
  // Without this the run would prove nothing.
  if (seen.script) failures.push(`${mode}: the script ran`);
  if (seen.found !== MUST) failures.push(`${mode}: ${seen.found} of ${MUST} paragraphs in the page`);
  for (const p of seen.low) failures.push(`${mode}: paragraph ${p.i} is not on the first screen (${p.shown ? `ends at ${p.bottom}` : "hidden"})`);
  if (!seen.english) failures.push(`${mode}: the way to the English words is not on the first screen`);
  console.log(`${mode}: the paragraphs end at ${seen.bottom} of 640`);
  if (!seen.call) failures.push(`${mode}: the number to call is not on the first screen`);
  close();
}
await stop();
note("web-first-screen", checked);
console.log(failures.length ? `first screen: FAILED\n${failures.join("\n")}` : `first screen: ok (${checked} ways)`);
process.exit(failures.length ? 1 : 0);
