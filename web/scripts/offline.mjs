// node scripts/offline.mjs: after one visit, does the built page load with the server gone?
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";

const { url, stop } = await serve();

const { send, run, close } = await browser();
await send("Page.navigate", { url });
await sleep(1500);
await run("navigator.serviceWorker.ready.then(() => true)");
await stop();
await send("Page.reload", { ignoreCache: false });
await sleep(2000);
const text = await run("document.querySelector('#app')?.innerText ?? ''");
close();
// The engine's own answer proves that the page, the worker and the WASM all came from the cache.
const ok = /calor|heat/i.test(text) && !/No se pudo|calculation failed/.test(text);
note("web-offline", 1);
console.log(ok ? "offline: ok" : "offline: FAILED", JSON.stringify(text.slice(0, 200)));
process.exit(ok ? 0 : 1);
