// A minimal DevTools client for headless Chromium, no GPU, no dependencies.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Serves the built page on a free random port. `stop` kills only that server. */
export async function serve() {
  const port = 20000 + Math.floor(Math.random() * 20000);
  const url = `http://127.0.0.1:${port}/`;
  // Through node: on Windows `node_modules/.bin/vite` is a shell script that cannot be spawned.
  const server = spawn(process.execPath, ["node_modules/vite/bin/vite.js", "preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { cwd: fileURLToPath(new URL("..", import.meta.url)) });
  for (let i = 0; ; i++) {
    if (server.exitCode !== null || i > 100) throw new Error("preview server did not start");
    if (await fetch(url).then((r) => r.ok, () => false)) break;
    await sleep(100);
  }
  const stop = async () => {
    server.kill();
    if (server.exitCode === null) await new Promise((resolve) => server.once("exit", resolve));
  };
  return { url, stop };
}

function chromiumPath() {
  const names = ["chromium", "chromium-browser", "google-chrome"];
  const found = process.env.CHROME ?? names.flatMap((n) => process.env.PATH.split(delimiter).map((d) => join(d, n))).find(existsSync);
  if (!found) throw new Error(`no browser: set CHROME or install one of ${names.join(", ")}`);
  return found;
}

/** `blockStorage` sets «block all site data», as a careful person may. */
export async function browser({ blockStorage = false } = {}) {
  const profile = mkdtempSync(join(tmpdir(), "abrigo-cdp-"));
  if (blockStorage) {
    mkdirSync(join(profile, "Default"));
    writeFileSync(join(profile, "Default", "Preferences"), JSON.stringify({ profile: { default_content_setting_values: { cookies: 2 } } }));
  }
  const chrome = spawn(chromiumPath(), [
    "--headless", "--disable-gpu", "--remote-debugging-port=0", "--hide-scrollbars",
    `--user-data-dir=${profile}`, "about:blank",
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
  const errors = [];
  ws.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.method === "Runtime.exceptionThrown") {
      errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
      console.error(errors.at(-1));
    }
    waiting.get(m.id)?.(m.result);
  };
  // A browser that stops answering must fail the check, not hang it.
  const send = (method, params = {}) =>
    new Promise((resolve, reject) => {
      const mine = ++id;
      const late = setTimeout(() => reject(new Error(`browser did not answer ${method}`)), 30_000);
      waiting.set(mine, (result) => {
        clearTimeout(late);
        waiting.delete(mine);
        resolve(result);
      });
      ws.send(JSON.stringify({ id: mine, method, params }));
    });
  // A script that fails inside the page must fail the check, not leave it half done.
  const run = async (expression) => {
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  await send("Runtime.enable");
  // Each profile is tens of megabytes: remove it, or a day of runs fills the disk.
  // Chromium's helpers may still be writing: a failed cleanup is retried at exit, never a failed check.
  const remove = () => {
    try {
      rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
    } catch {}
  };
  process.once("exit", remove);
  const close = () => {
    ws.close();
    chrome.once("exit", remove);
    chrome.kill();
  };
  return { send, run, close, errors };
}
