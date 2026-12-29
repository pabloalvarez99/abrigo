// A minimal DevTools client for headless Chromium, no GPU, no dependencies.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:net";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";
import { fileURLToPath } from "node:url";

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** A port nobody holds, as the system hands them out. */
export function freePort() {
  return new Promise((resolve, reject) => {
    const probe = createServer().once("error", reject).listen(0, "127.0.0.1", () => {
      const { port } = probe.address();
      probe.close(() => resolve(port));
    });
  });
}

/**
 * Serves the built page on a free port, trying three. `stop` kills only that server.
 * `pick` is for waits.mjs, which hands out a taken one on purpose.
 */
export async function serve({ pick = freePort } = {}) {
  let said = "";
  for (let attempt = 0; attempt < 3; attempt++) {
    const port = await pick();
    const url = `http://127.0.0.1:${port}/`;
    // Through node: on Windows `node_modules/.bin/vite` is a shell script that cannot be spawned.
    const server = spawn(process.execPath, ["node_modules/vite/bin/vite.js", "preview", "--host", "127.0.0.1", "--port", String(port), "--strictPort"], { cwd: fileURLToPath(new URL("..", import.meta.url)) });
    said = "";
    for (const out of [server.stdout, server.stderr]) out.on("data", (d) => (said += d));
    let gone = false;
    const closed = new Promise((resolve) => server.once("close", () => resolve((gone = true))));
    const stop = async () => {
      server.kill();
      await closed;
    };
    // Ready is this process saying so: whoever holds a taken port answers too.
    for (let i = 0; i < 100 && !gone; i++) {
      const listening = said.replace(/\x1b\[[0-9;]*m/g, "").includes(`:${port}/`);
      if (listening && (await fetch(url).then((r) => r.ok, () => false))) return { url, stop };
      await sleep(100);
    }
    await stop();
  }
  throw new Error(`preview server did not start in three tries; the last one said:\n${said}`);
}

// Browsers are tied to this process: however it ends, the process group opened here goes with it.
// Nothing is looked for by name. SIGKILL of this process cannot be covered: nothing runs then.
const running = new Set();
// Windows has no process groups to signal: only the browser itself is killed there.
const grouped = process.platform !== "win32";
const sweep = () => running.forEach((end) => end());
process.on("exit", sweep);
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
  process.once(signal, () => {
    sweep();
    process.kill(process.pid, signal);
  });
}
function killGroup(child) {
  try {
    if (grouped) process.kill(-child.pid, "SIGKILL");
    else child.kill("SIGKILL");
  } catch {} // Already gone.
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
  ], { detached: grouped });
  // Each profile is tens of megabytes: remove it, or a day of runs fills the disk.
  // Chromium's helpers may still be writing: a failed cleanup is retried at exit, never a failed check.
  const remove = () => {
    try {
      rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 });
    } catch {}
  };
  const end = () => {
    killGroup(chrome);
    remove();
  };
  running.add(end);
  chrome.once("exit", () => {
    end();
    running.delete(end);
  });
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
  const close = () => {
    ws.close();
    chrome.kill();
  };
  return { send, run, close, errors };
}
