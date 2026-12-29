// node scripts/shot.mjs <url> <out-dir>: phone and desktop screenshots with headless Chromium, no GPU.
// One browser per screen: switching viewports inside one headless session hangs captures.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { browser, sleep } from "./cdp.mjs";

const [url, out] = process.argv.slice(2);

async function screen(name, width, height, mobile, scheme) {
  const { send, run, close } = await browser();
  // The ranking tries every measure in turn: wait for it before looking.
  const ranked = async () => {
    for (let i = 0; i < 100 && !(await run("!!document.querySelector('#top .measure') && !/Calculando|Working/.test(document.querySelector('#ranking').textContent)")); i++) await sleep(200);
  };
  const shot = async (suffix, params = { captureBeyondViewport: true }) => {
    await sleep(500);
    await ranked();
    const { data } = await send("Page.captureScreenshot", params);
    writeFileSync(join(out, `${name}${suffix}.png`), Buffer.from(data, "base64"));
  };

  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile });
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  await send("Page.navigate", { url });
  await sleep(1500);
  await run("if (document.documentElement.lang !== 'es') document.querySelector('#lang').click()");
  await shot("");
  // The demo: no other fires, permanent vents, then the roof.
  await run("for (const s of document.querySelectorAll('.fires select')) { s.value = 'no'; s.dispatchEvent(new Event('change')); }");
  await run("for (const v of ['ventilation', 'co-alarm', 'ceiling-insulation']) document.querySelector(`input[value=${v}]`).click()");
  await shot("-after");
  console.log(name, "scrollWidth", await run("document.documentElement.scrollWidth"), "of", width);
  if (mobile) {
    await run("scrollTo(0, document.querySelector('fieldset').offsetTop - 340)");
    await shot("-scrolled", {});
  }
  close();
}

await screen("phone", 360, 780, true, "light");
await screen("phone-dark", 360, 780, true, "dark");
await screen("desktop", 1280, 860, false, "light");
process.exit(0);
