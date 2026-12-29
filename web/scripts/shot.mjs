// node scripts/shot.mjs <url> <out-dir>: phone and desktop screenshots with headless Chromium, no GPU.
// One browser per screen: switching viewports inside one headless session hangs captures.
import { spawn } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [url, out] = process.argv.slice(2);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function screen(name, width, height, mobile, scheme) {
  const chrome = spawn(process.env.CHROME ?? "chromium", [
    "--headless", "--disable-gpu", "--remote-debugging-port=0", "--hide-scrollbars",
    `--user-data-dir=${mkdtempSync(join(tmpdir(), "shot-"))}`, "about:blank",
  ]);
  const endpoint = await new Promise((resolve) => chrome.stderr.on("data", (d) => {
    const m = /DevTools listening on (ws:\S+)/.exec(String(d));
    if (m) resolve(m[1]);
  }));
  const targets = await (await fetch(`http://127.0.0.1:${new URL(endpoint).port}/json/list`)).json();
  const ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
  await new Promise((r) => (ws.onopen = r));
  let id = 0;
  const waiting = new Map();
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.method === "Runtime.exceptionThrown") console.error(m.params.exceptionDetails.exception?.description);
    waiting.get(m.id)?.(m.result);
  };
  const send = (method, params = {}) => new Promise((r) => { waiting.set(++id, r); ws.send(JSON.stringify({ id, method, params })); });
  const run = async (expression) => (await send("Runtime.evaluate", { expression, returnByValue: true })).result.value;
  const shot = async (suffix, params = { captureBeyondViewport: true }) => {
    await sleep(800);
    const { data } = await send("Page.captureScreenshot", params);
    writeFileSync(join(out, `${name}${suffix}.png`), Buffer.from(data, "base64"));
  };

  await send("Runtime.enable");
  await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile });
  await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  await send("Page.navigate", { url });
  await sleep(1500);
  await run("if (document.documentElement.lang !== 'es') document.querySelector('#lang').click()");
  await shot("");
  await run("for (const b of document.querySelectorAll('input[type=checkbox]')) b.click()");
  await shot("-after");
  console.log(name, "scrollWidth", await run("document.documentElement.scrollWidth"), "of", width);
  if (mobile) {
    await run("scrollTo(0, document.querySelector('fieldset').offsetTop - 340)");
    await shot("-scrolled", {});
  }
  ws.close();
  chrome.kill();
}

await screen("phone", 360, 780, true, "light");
await screen("phone-dark", 360, 780, true, "dark");
await screen("desktop", 1280, 860, false, "light");
process.exit(0);
