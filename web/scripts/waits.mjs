// node scripts/waits.mjs: waiting for a scene that never appears, or a step that cannot be done, is not a
// pass. After `npm run build`.
import { browser, serve } from "./cdp.mjs";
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
note("web-waits", checked);
console.log(failures.length ? `waits: FAILED\n${failures.join("\n")}` : `waits: ok (${checked} checks)`);
process.exit(failures.length ? 1 : 0);
