// node scripts/offline.mjs: after one visit, does the built page load with the server gone?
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
close();
const ok = answered && !/No se pudo|calculation failed/.test(text);
note("web-offline", 1);
console.log(ok ? "offline: ok" : "offline: FAILED", JSON.stringify(text.slice(0, 200)));
process.exit(ok ? 0 : 1);
