// node scripts/waits.mjs: waiting for a scene that never appears, or a step that cannot be done, is not a
// pass, and a taken port is not our server. After `npm run build`.
import { execFileSync, spawn } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { browser, freePort, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";
import { arrive, shown } from "./scene.mjs";

const { url, stop } = await serve();
const page = await browser();
const { run, close } = page;
const failures = [];
let checked = 0;
const expect = (what, holds) => {
  checked++;
  if (!holds) failures.push(what);
};
await arrive(page, url, "es", {});
// Without this the two refusals below would prove nothing.
expect("the page as it arrives was not seen", await shown(run, []));
expect("a sentence that never appears passed", !(await shown(run, ["ESTA FRASE NO EXISTE"])));
const step = await arrive(page, url, "es", { tick: ["no-such-measure"] }).then(() => "passed", () => "failed");
expect("a step on something that is not there passed", step === "failed");
close();
await stop();

// A port held on purpose by something that answers: our server dies there and the next one is tried.
const squatter = createServer((_, response) => response.end("not ours"));
await new Promise((resolve) => squatter.listen(0, "127.0.0.1", resolve));
const taken = squatter.address().port;
let tries = 0;
const second = await serve({ pick: async () => (tries++ ? freePort() : taken) });
expect("a taken port was served as ours", tries === 2 && !second.url.includes(`:${taken}/`));
await second.stop();
const said = await serve({ pick: async () => taken }).then(async (s) => (await s.stop(), ""), (e) => e.message);
expect("three taken ports did not fail saying why", said.includes("already in use"));
squatter.close();
// A script that ends without close(), by itself, by an error or by a signal, leaves no browser.
const alive = (folder) => execFileSync("ps", ["-A", "-ww", "-o", "args="], { encoding: "utf8", maxBuffer: 16e6 }).split("\n").filter((line) => line.includes(folder + "/")).length;
for (const [how, end, signal] of process.platform === "win32" ? [] : [
  ["exit without close()", "process.exit(0)"],
  ["an error", "throw new Error('on purpose')"],
  ["SIGTERM", "setInterval(() => {}, 1000)", "SIGTERM"],
  ["SIGINT", "setInterval(() => {}, 1000)", "SIGINT"],
]) {
  const folder = mkdtempSync(join(tmpdir(), "orphan-"));
  const code = `const { browser } = await import(${JSON.stringify(new URL("cdp.mjs", import.meta.url).href)});
    await browser();
    console.log("ready");
    process.stdin.once("data", () => { ${end}; });`;
  const child = spawn(process.execPath, ["--input-type=module", "-e", signal ? code.replace(/process\.stdin.*$/, end) : code], { env: { ...process.env, TMPDIR: folder }, stdio: ["pipe", "pipe", "ignore"] });
  const gone = new Promise((resolve) => child.once("exit", resolve));
  await Promise.race([new Promise((resolve) => child.stdout.once("data", resolve)), gone]);
  const seen = alive(folder);
  if (signal) child.kill(signal);
  else child.stdin.write("go\n");
  await gone;
  for (let i = 0; i < 100 && alive(folder); i++) await sleep(100);
  // Without seeing it first, finding none would prove nothing.
  expect(`${how} left a browser (${seen} seen before, ${alive(folder)} after)`, seen > 0 && !alive(folder));
  rmSync(folder, { recursive: true, force: true, maxRetries: 5 });
}
note("web-waits", checked);
console.log(failures.length ? `waits: FAILED\n${failures.join("\n")}` : `waits: ok (${checked} checks)`);
process.exit(failures.length ? 1 : 0);
