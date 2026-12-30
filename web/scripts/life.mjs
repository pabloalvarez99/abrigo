// node scripts/life.mjs: a warning a life depends on goes up in the same instant as the answer, with the
// engine at work, when it fails, when it never answers and when its file does not load.
import { readdirSync, renameSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { browser, serve, sleep } from "./cdp.mjs";
import { note } from "./gate.mjs";

let server = await serve();
const failures = [];
// One for each way the engine can be, and one for the page without its script.
let checked = 0;
const set = (name, value) => `(()=>{const s=document.querySelector('select[name=${name}]');s.value='${value}';s.dispatchEvent(new Event('change'))})()`;
// Each answer and the words that must be up, read in the same turn as the change.
const cases = [["flueChecked", "no", /No selles ni aísles|Do not seal or insulate/], ["brazier", "yes", /brasero|brazier/i], ["otherStove", "yes", /otra estufa|another gas/i], ["waterHeater", "yes", /calefón|water heater/i], ["heater", "kerosene", /botan? los gases|vents? (its|their) gases/i], ["heater", "lpg", /botan? los gases|vents? (its|their) gases/i], ["heater", "brazier", /brasero[\s\S]*SENAPRED|brazier[\s\S]*SENAPRED/i], ["heater", "unknown", /no sabes qué estufa|do not know which/i]];

// Every answer of the form, one at a time, from a few homes. Run in the page: whenever an answer jumps to the
// warnings, the order to leave and its numbers must be whole on the screen.
const jumps = `((font)=>{
  const real=Element.prototype.scrollIntoView;let jumped=false;
  Element.prototype.scrollIntoView=function(o){if(this.closest('#life'))jumped=true;real.call(this,o)};
  document.documentElement.style.fontSize=font;
  const q=(s)=>document.querySelector(s),visible=(e)=>!!e&&e.checkVisibility();
  const put=(name,value)=>{const s=q('select[name='+name+']');
    if(s){s.value=value;s.dispatchEvent(new Event('change'));return}
    const r=q('input[name='+name+'][value="'+value+'"]');if(r)r.click();else document.querySelectorAll('input[name='+name+']').forEach((x)=>x.checked=false)};
  const no={brazier:'no',otherStove:'no',gasCooker:'no',waterHeater:'no'};
  const homes=[{},{...no,heater:'electric'},{...no,brazier:'yes',heater:'electric'},{...no,heater:'no',rest:'electric'},{...no,heater:'wood',woodStove:'double'},{...no,heater:'no',rest:'wood'}];
  const names=['brazier','otherStove','gasCooker','waterHeater','vents','coAlarm','heater','rest','woodStove','flueChecked'];
  const reset=(home)=>{for(const n of names)put(n,home[n]??'')};
  const wrong=[],seen=new Set();
  for(const home of homes){
    reset(home);
    for(const name of names){
      const controls=[...document.querySelectorAll('[name='+name+']')];
      const values=controls[0]?.tagName==='SELECT'?[...controls[0].options].map((o)=>o.value):controls.map((c)=>c.value);
      for(const value of values){
        reset(home);
        const at=[...document.querySelectorAll('[name='+name+']')].find((c)=>visible(c)&&(c.tagName==='SELECT'||c.value===value));
        if(!at)continue;
        at.scrollIntoView({block:'center'});jumped=false;
        put(name,value);
        if(!jumped)continue;
        seen.add(name+'='+value);
        const p=q('#life p'),r=p.getBoundingClientRect(),text=p.textContent;
        const order=/(salgan todos|everyone out)[\\s\\S]*131/.test(text)&&(p.dataset.code!=='brazier-out'||/132/.test(text));
        // Right under the order, for whoever cannot leave: whole on the screen with ordinary letters.
        const next=p.nextElementSibling,trapped=!!next&&/(No puedes salir[\\s\\S]*132[\\s\\S]*Bomberos lo autorice|Cannot get out[\\s\\S]*132[\\s\\S]*fire brigade says you may)/.test(next.textContent)&&(font!==''||next.getBoundingClientRect().bottom<=innerHeight+1);
        if(!order||!trapped||r.top<-1||r.bottom>innerHeight+1)wrong.push(JSON.stringify(home)+' '+name+'='+value+' «'+text.slice(0,30)+'» '+Math.round(r.top)+'-'+Math.round(r.bottom)+'/'+innerHeight);
      }
    }
  }
  reset({});
  document.documentElement.style.fontSize='';Element.prototype.scrollIntoView=real;
  return {wrong,seen:[...seen]};
})`;
/** The answers that must have jumped, or the walk above went blind. */
const MUST_JUMP = ["brazier=yes", "brazier=unknown", "otherStove=yes", "gasCooker=yes", "waterHeater=yes", "heater=kerosene", "heater=lpg", "heater=brazier", "heater=unknown", "rest=kerosene", "woodStove=unknown", "flueChecked=no"];

// A stand-in for the engine's worker; the real one cannot be blocked from the page's side.
const stand = (answer) => `window.Worker = class { postMessage() { ${answer} } terminate() {} };`;
const engines = {
  working: { ready: "!!document.querySelector('#top .measure')?.offsetParent" },
  failing: { instead: stand("setTimeout(() => this.onerror?.(), 0);"), ready: "!!document.querySelector('#retry')" },
  silent: { instead: stand(""), ready: "!!document.querySelector('.fires select')" },
  // The real worker, served without the engine's file. Last: it restarts the server.
  missing: { noFile: true, ready: "!!document.querySelector('#retry')" },
};

const assets = fileURLToPath(new URL("../dist/assets/", import.meta.url));
for (const [engine, { instead, ready, noFile }] of Object.entries(engines)) {
  const blocked = engine !== "working";
  const started = Date.now();
  let hidden = null;
  if (noFile) {
    await server.stop();
    const names = readdirSync(assets).filter((n) => n.endsWith(".wasm"));
    if (names.length !== 1) throw new Error(`one engine file expected, found ${names.length}`);
    hidden = assets + names[0];
    renameSync(hidden, `${hidden}.away`);
    server = await serve();
  }
  const { send, run, close, errors } = await browser();
  await send("Emulation.setDeviceMetricsOverride", { width: 320, height: 568, deviceScaleFactor: 1, mobile: true });
  await send("Page.enable");
  if (instead) await send("Page.addScriptToEvaluateOnNewDocument", { source: instead });
  await send("Page.navigate", { url: server.url });
  for (let i = 0; i < 150 && !(await run(ready)); i++) await sleep(100);
  // Without this the run would prove nothing.
  if (!(await run(ready))) failures.push(`engine ${engine}: the page never got ready`);
  if (blocked && (await run("!!document.querySelector('.measure')"))) failures.push(`engine ${engine}: it was still used`);
  // Nothing about fire comes answered, and a calm note says what to read meanwhile, on paper too.
  const note = `(()=>{const e=document.querySelector('#unasked');const shown=(s)=>[...e.querySelectorAll(s)].some((x)=>x.checkVisibility());
    return {text:e.textContent,height:e.getBoundingClientRect().height,paper:shown('.onpaper a[href*=senapred]'),
    chosen:['brazier','otherStove','gasCooker','waterHeater','heater','rest'].map((n)=>document.querySelector('select[name='+n+']').value).join('')}})()`;
  for (const words of [/Aún no nos dices[\s\S]*brasero|You have not told us[\s\S]*brazier/, null]) {
    const at = await run(note);
    if (at.chosen !== "") failures.push(`engine ${engine}: a fire question came answered (${at.chosen})`);
    if (words && (!words.test(at.text) || !at.height)) failures.push(`engine ${engine}: no note about the unanswered questions`);
    await send("Emulation.setEmulatedMedia", { media: "print" });
    if (!(await run(note)).paper) failures.push(`engine ${engine}: the printed page lacks the warnings`);
    await send("Emulation.setEmulatedMedia", { media: "screen" });
    // The other language says it too.
    const before = await run("document.querySelector('#unasked p').textContent");
    await run("document.querySelector('#lang').click()");
    for (let i = 0; i < 100 && !(await run("!!document.querySelector('#unasked p')")); i++) await sleep(100);
    if ((await run("document.querySelector('#unasked p')?.textContent")) === before) failures.push(`engine ${engine}: the note did not change language`);
  }
  // What to do if someone feels unwell is on the first screen, with nothing to open.
  const ill = await run("(()=>{scrollTo(0,0);const e=document.querySelector('.ill');const r=e?.getBoundingClientRect();return !!e&&/131/.test(e.textContent)&&e.checkVisibility()&&r.bottom<=innerHeight})()");
  if (!ill) failures.push(`engine ${engine}: the line about feeling unwell is not on the first screen`);
  // Old answers kept by the browser, in storage or in the form itself, do not come back.
  await run("try{localStorage.setItem('abrigo',JSON.stringify({brazier:'no',heater:'electric'}))}catch{};document.querySelector('select[name=brazier]').value='no'");
  await send("Page.reload");
  await sleep(500);
  for (let i = 0; i < 150 && !(await run(ready)); i++) await sleep(100);
  if ((await run(note)).chosen !== "") failures.push(`engine ${engine}: an old answer came back`);
  for (const name of ["brazier", "otherStove", "gasCooker", "waterHeater"]) await run(set(name, "no"));
  if (!(await run(note)).height) failures.push(`engine ${engine}: the note left with the heater unanswered`);
  await run(set("heater", "no"));
  if (!(await run(note)).height) failures.push(`engine ${engine}: «none of those» was taken as knowing what heats`);
  await run(set("rest", "electric"));
  if ((await run(note)).text !== "") failures.push(`engine ${engine}: the note stayed with everything answered`);
  // With no engine, the stove is named on the same screen: an open one warns there too.
  for (const [name, value, words] of blocked ? [...cases, ["woodStove", "salamander", /salamandra|salamander|botan? los gases|vents? (its|their) gases/i]] : cases) {
    // Answered from where the question is, which may be far below the warning.
    const seen = await run(`(()=>{document.querySelector('select[name=${name}]').scrollIntoView({block:'center'});${set(name, value)};
      return [...document.querySelectorAll('#life p')].map((p)=>{const r=p.getBoundingClientRect();return {text:p.textContent,shown:r.height>0&&r.bottom>0&&r.top<innerHeight}})})()`);
    const all = seen.map((p) => p.text).join(" ");
    if (!words.test(all)) failures.push(`engine ${engine}: ${name}=${value} showed nothing at once`);
    else if (!seen.some((p) => p.shown && /131|SENAPRED|gas|calefón|water heater|estufa|heater|flue/i.test(p.text))) failures.push(`engine ${engine}: ${name}=${value} is off the screen`);
    // With large letters both paragraphs do not fit: the one on the screen is the order to leave for that answer.
    if (name === "brazier" || name === "otherStove" || value === "brazier") {
      await run(set(name, name === "heater" ? "electric" : "no"));
      const first = await run(`(()=>{document.documentElement.style.fontSize='200%';document.querySelector('select[name=${name}]').scrollIntoView({block:'center'});${set(name, value)};
        const r=document.querySelector('#life [data-code="${name === "otherStove" ? "order-out" : "brazier-out"}"]').getBoundingClientRect();document.documentElement.style.fontSize='';return [Math.round(r.top),innerHeight,Math.round(r.bottom)]})()`);
      // The order is seen whole, down to its numbers.
      if (!(first[0] >= -1 && first[0] < first[1] / 2) || first[2] > first[1]) failures.push(`engine ${engine}: ${name}=${value} with large letters leaves the evacuation off the screen: ${first}`);
    }
    if (name === "woodStove" || name === "flueChecked") await run(set(name, ""));
    else if (name !== "heater") await run(set(name, "no"));
    else await run(set(name, blocked ? "" : "electric"));
  }
  // «Yes» to a brazier, then paraffin: what the jump lands on names the suspicion and 131, on screen and on paper.
  for (let turn = 0; turn < 2; turn++) {
    // One question pending: the guide and its printed copy are up.
    await run(set("otherStove", ""));
    await run(set("brazier", "yes"));
    const landed = await run(`(()=>{document.documentElement.style.fontSize='200%';document.querySelector('select[name=heater]').scrollIntoView({block:'center'});${set("heater", "kerosene")};
      const p=[...document.querySelectorAll('#life p')].find((x)=>x.getBoundingClientRect().bottom>1);const r=p?.getBoundingClientRect();document.documentElement.style.fontSize='';
      return {text:p?.textContent??'',top:Math.round(r?.top??-99),bottom:Math.round(r?.bottom??-99),height:innerHeight}})()`);
    await send("Emulation.setEmulatedMedia", { media: "print" });
    const paper = await run("[...document.querySelectorAll('#unasked .onpaper p[data-code]')].find((p)=>p.checkVisibility())?.textContent??''");
    await send("Emulation.setEmulatedMedia", { media: "screen" });
    const names = /(sospecha|suspicion)[\s\S]*131/;
    if (!names.test(landed.text) || landed.top < -1 || landed.bottom > landed.height) failures.push(`engine ${engine}: brazier then paraffin lands on «${landed.text}» ${landed.top}-${landed.bottom}/${landed.height}`);
    if (!names.test(paper)) failures.push(`engine ${engine}: the printed copy opens with «${paper}»`);
    await run(set("heater", blocked ? "" : "electric"));
    await run(set("brazier", "no"));
    await run(set("otherStove", "no"));
    const before = await run("document.querySelector('#lang').textContent");
    await run("document.querySelector('#lang').click()");
    for (let i = 0; i < 100 && (await run(`document.querySelector('#lang').textContent===${JSON.stringify(before)}||!document.querySelector('select[name=brazier]')`)); i++) await sleep(100);
    for (let i = 0; i < 150 && !(await run(ready)); i++) await sleep(100);
  }
  if (!blocked) {
    // An open wood stove is said by its drawing: its warning is up in the same turn.
    await run(set("heater", "wood"));
    const open = await run(`(()=>{const r=document.querySelector('input[name=woodStove][value=salamander]');r.scrollIntoView({block:'center'});r.click();
      const p=document.querySelector('#life p');return !!p&&p.getBoundingClientRect().bottom>0&&p.getBoundingClientRect().top<innerHeight})()`);
    if (!open) failures.push("engine working: an open stove showed nothing at once");
    await run("document.querySelector('input[name=woodStove][value=double]').click()");
    // With an unknown heater the figures still come, and say what they assume.
    await run(set("heater", "unknown"));
    const said = "/parafina|paraffin/i.test(document.querySelector('#notes').textContent)";
    for (let i = 0; i < 150 && !(await run(said)); i++) await sleep(100);
    if (!(await run(said))) failures.push("engine working: an unknown heater gave no figures that say what they assume");
    await run(set("heater", "electric"));
  }
  if (await run("document.querySelector('#life').textContent !== ''")) failures.push(`engine ${engine}: a warning stayed after taking the answer back`);
  for (let turn = 0; turn < 2; turn++) {
    const lang = await run("document.documentElement.lang");
    for (const [width, height] of [[320, 568], [390, 844]]) {
      await send("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: true });
      for (const font of ["", "200%"]) {
        const { wrong, seen } = await run(`${jumps}(${JSON.stringify(font)})`);
        const where = `engine ${engine}, ${lang} ${width}x${height} ${font || "100%"}`;
        for (const must of MUST_JUMP) if (!seen.includes(must)) failures.push(`${where}: ${must} did not jump`);
        if (wrong.length) failures.push(`${where}: ${wrong.length} jumps land without the order to leave, first ${wrong.slice(0, 3).join(" | ")}`);
      }
    }
    await run("document.querySelector('#lang').click()");
    for (let i = 0; i < 100 && (await run(`document.documentElement.lang===${JSON.stringify(lang)}||!document.querySelector('select[name=brazier]')`)); i++) await sleep(100);
    for (let i = 0; i < 150 && !(await run(ready)); i++) await sleep(100);
  }
  // A file that did not load is what is being tried; anything else is a fault.
  if (!noFile) failures.push(...errors);
  console.log(`engine ${engine}: ${Date.now() - started} ms`);
  checked++;
  close();
  if (hidden) renameSync(`${hidden}.away`, hidden);
}
await server.stop();

// If the page's own script does not arrive, the warnings are already in the HTML.
{
  const entries = readdirSync(assets).filter((n) => /^index-.*\.js$/.test(n));
  if (entries.length !== 1) throw new Error(`one entry script expected, found ${entries.length}`);
  const entry = assets + entries[0];
  renameSync(entry, `${entry}.away`);
  const { send, run, close } = await browser();
  try {
    server = await serve();
    await send("Emulation.setDeviceMetricsOverride", { width: 320, height: 568, deviceScaleFactor: 1, mobile: true });
    await send("Page.navigate", { url: server.url });
    await sleep(1500);
    for (const media of ["screen", "print"]) {
      await send("Emulation.setEmulatedMedia", { media });
      const text = await run("document.body.innerText");
      if (!/SENAPRED[\s\S]*131/.test(text) || !/call 131|emergency services/.test(text)) failures.push(`no script, ${media}: the warnings are not there`);
    }
    await server.stop();
    checked++;
  } finally {
    close();
    renameSync(`${entry}.away`, entry);
  }
}
note("web-life", checked);
console.log(failures.length ? `life warnings: FAILED\n${failures.join("\n")}` : "life warnings: ok");
process.exit(failures.length ? 1 : 0);
