// node scripts/offline.mjs: after one visit, does the built page load with the server gone?
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";
import { browser, sleep } from "./cdp.mjs";

const root = fileURLToPath(new URL("..", import.meta.url));
const port = 5312;
const server = spawn("node_modules/.bin/vite", ["preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { cwd: root });
await new Promise((resolve) => server.stdout.on("data", (d) => String(d).includes(String(port)) && resolve()));

const { send, run, close } = await browser();
await send("Page.navigate", { url: `http://127.0.0.1:${port}/` });
await sleep(1500);
await run("navigator.serviceWorker.ready.then(() => true)");
server.kill();
await new Promise((resolve) => server.once("exit", resolve));
await send("Page.reload", { ignoreCache: false });
await sleep(2000);
const text = await run("document.querySelector('#app')?.innerText ?? ''");
close();
// The engine's own answer proves that the page, the worker and the WASM all came from the cache.
const ok = /calor|heat/i.test(text) && !/No se pudo|calculation failed/.test(text);
console.log(ok ? "offline: ok" : "offline: FAILED", JSON.stringify(text.slice(0, 200)));
process.exit(ok ? 0 : 1);
