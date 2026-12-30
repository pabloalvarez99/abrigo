// node scripts/offline.mjs: after one visit, does the built page load with the server gone? And is a
// new version saved from the server, not from what the browser still holds?
import { appendFileSync, cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";
import { RANKED, waiter } from "./scene.mjs";

const { url, stop } = await serve();

const { send, run, close } = await browser();
await send("Page.navigate", { url });
await sleep(1500);
await run("navigator.serviceWorker.ready.then(() => true)");
await stop();
// The mark is gone once the reloaded page is the one being asked.
await run("window.before = true");
await send("Page.reload", { ignoreCache: false });
// Ranked cards prove that the page, the worker and the engine all came from the cache: the title and
// the warnings in the HTML are there without any of them.
// Asked in the middle of the reload the question throws: that is "not yet", and time still runs out.
const answered = await waiter((expression) => run(expression).catch(() => false))("!window.before && " + RANKED);
const text = await run("document.querySelector('#app')?.innerText ?? ''");
const dated = await run("/Los precios cambian|Prices change/.test(document.querySelector('footer')?.textContent ?? '')");
close();
const ok = answered && !/No se pudo|calculation failed/.test(text);
note("web-offline", 1);
console.log(ok ? "offline: ok" : "offline: FAILED", JSON.stringify(text.slice(0, 200)));
console.log(dated ? "old prices: ok" : "old prices: FAILED, the page does not say what to do when they are old");

/** A static host lets the browser keep a file for some minutes: GitHub Pages, ten. */
async function updates() {
  const root = mkdtempSync(join(tmpdir(), "abrigo-update-"));
  cpSync(fileURLToPath(new URL("../dist", import.meta.url)), root, { recursive: true });
  const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };
  const server = createServer((request, response) => {
    const { pathname } = new URL(request.url, "http://x");
    try {
      const file = join(root, pathname.endsWith("/") ? `${pathname}index.html` : pathname);
      const body = readFileSync(file);
      response.writeHead(200, { "content-type": types[extname(file)] ?? "application/octet-stream", "cache-control": "max-age=600" }).end(body);
    } catch {
      response.writeHead(404).end();
    }
  });
  await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
  const page = await browser();
  const until = waiter((expression) => page.run(expression).catch(() => false));
  try {
    await page.send("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/` });
    if (!(await until("!!navigator.serviceWorker.controller"))) return false;
    appendFileSync(join(root, "index.html"), "<!-- next version -->");
    const worker = join(root, "sw.js");
    writeFileSync(worker, readFileSync(worker, "utf8").replace(/abrigo-[0-9a-f]{12}/, "abrigo-next"));
    await page.run("navigator.serviceWorker.getRegistration().then((r) => r.update()).then(() => true)");
    if (!(await until("caches.keys().then((keys) => keys.join() === 'abrigo-next')"))) return false;
    return await page.run("caches.match('./').then((r) => r.text()).then((t) => t.includes('next version'))");
  } finally {
    page.close();
    server.closeAllConnections();
    server.close();
    rmSync(root, { recursive: true, force: true });
  }
}
const updated = await updates();
note("web-offline", 1);
console.log(updated ? "update: ok" : "update: FAILED, the page saved is the one of the version before");
process.exit(ok && dated && updated ? 0 : 1);
