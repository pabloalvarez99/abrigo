// node scripts/waits.mjs: waiting for a scene that never appears, or a step that cannot be done, is not a
// pass, and a taken port is not our server. After `npm run build`.
import { createServer } from "node:http";
import { browser, freePort, serve } from "./cdp.mjs";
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
note("web-waits", checked);
console.log(failures.length ? `waits: FAILED\n${failures.join("\n")}` : `waits: ok (${checked} checks)`);
process.exit(failures.length ? 1 : 0);
