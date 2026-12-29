// node scripts/storage.mjs: with the browser blocking all site data, the built page still answers, ranks and warns.
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";

const { url, stop } = await serve();
const { send, run, close, errors } = await browser({ blockStorage: true });
await send("Page.navigate", { url });
for (let i = 0; i < 200 && !(await run("!!document.querySelector('#top .measure')")); i++) await sleep(100);
const seen = await run(`(() => {
  const blocked = (() => { try { localStorage.getItem("x"); return false; } catch { return true; } })();
  return { blocked, cards: document.querySelectorAll("#top .measure").length, warnings: document.querySelectorAll("#air p").length, figures: document.querySelector("#temps")?.textContent ?? "" };
})()`);
close();
await stop();
const problems = [];
// Without this the run would prove nothing.
if (!seen?.blocked) problems.push("storage was not blocked");
if (!seen?.cards) problems.push("nothing ranked");
if (!seen?.warnings) problems.push("no warnings");
if (!seen?.figures.includes("°C")) problems.push("no figures");
problems.push(...errors);
note("web-storage", 1);
console.log(problems.length ? `storage blocked: FAILED ${problems.join("; ")}` : `storage blocked: ok (${seen.cards} cards, ${seen.warnings} warnings)`);
process.exit(problems.length ? 1 : 0);
