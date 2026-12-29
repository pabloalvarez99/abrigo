// A minimal DevTools client for headless Chromium, no GPU, no dependencies.
import { spawn } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

export async function browser() {
  const chrome = spawn(process.env.CHROME ?? "chromium", [
    "--headless", "--disable-gpu", "--remote-debugging-port=0", "--hide-scrollbars",
    `--user-data-dir=${mkdtempSync(join(tmpdir(), "cdp-"))}`, "about:blank",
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
  const run = async (expression) => (await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true })).result.value;
  await send("Runtime.enable");
  return { send, run, close: () => { ws.close(); chrome.kill(); } };
}
