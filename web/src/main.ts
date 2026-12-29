import { workerClient, type Ask } from "./client";
import { ELEMENTS, type Catalog, type Lang, type Range, type Result, type Scenario } from "./contract";
import { STRINGS, type Key } from "./i18n";
import { num, range } from "./format";
import { sectionSvg, strength } from "./section";
import "./style.css";

// Listing them here puts every city's weather in the build, so the offline cache holds it.
const weather = import.meta.glob<string>("../../data/climate/*.csv", { query: "?url", import: "default", eager: true });
const loaded = new Map<string, Promise<boolean>>();

/** Hands a city's weather to the engine, once. */
function loadClimate(city: string): Promise<boolean> {
  let done = loaded.get(city);
  if (!done) {
    done = fetch(weather[`../../data/climate/${city}.csv`]!)
      .then((r) => (r.ok ? r.text() : Promise.reject()))
      .then(async (csv) => (await ask({ v: 1, op: "climate", city, csv })).ok)
      .catch(() => false);
    loaded.set(city, done);
    // A failed download may work on the next try.
    void done.then((ok) => ok || loaded.delete(city));
  }
  return done;
}

const app = document.querySelector<HTMLElement>("#app")!;
let lang: Lang = navigator.language.startsWith("en") ? "en" : "es";
const t = (key: Key) => STRINGS[lang][key];

const esc = (s: string) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

let ask: Ask = workerClient();
let mock = false;

async function load(): Promise<void> {
  app.innerHTML = `<p class="notice">${t("loading")}</p>`;
  let catalog = await ask<Catalog>({ v: 1, op: "catalog" });
  // Design fixtures exist only in the dev server; the production build drops this branch.
  if (import.meta.env.DEV && !catalog.ok) {
    ask = (await import("./mock")).mockAsk;
    mock = true;
    catalog = await ask<Catalog>({ v: 1, op: "catalog" });
  }
  if (!catalog.ok) return message(catalog.error);
  start(catalog);
}

function message(error: string): void {
  app.innerHTML = `${header()}<p class="notice" role="alert">${t(error === "engine_not_ready" ? "notReady" : "failed")}</p>`;
  bindLanguage(() => message(error));
}

function header(): string {
  document.documentElement.lang = lang;
  document.title = `abrigo — ${t("title")}`;
  return `<header><p class="brand">abrigo</p><button type="button" id="lang" lang="${lang === "es" ? "en" : "es"}">${t("other")}</button><h1>${t("title")}</h1></header>`;
}

function bindLanguage(redraw: () => void): void {
  document.querySelector("#lang")!.addEventListener("click", () => {
    lang = lang === "es" ? "en" : "es";
    redraw();
    document.querySelector<HTMLElement>("#lang")!.focus();
  });
}

function start(catalog: Catalog): void {
  const first = <T>(list: T[]): T => list[0]!;
  const scenario: Scenario = {
    city: (catalog.cities.find((c) => c.id === "concepcion") ?? first(catalog.cities)).id,
    house: first(catalog.houses).id,
    heater: first(catalog.heaters).id,
    measures: [],
  };
  let latest = 0;

  const draw = () => {
    const options = <T extends { id: string }>(list: T[], chosen: string, label: (item: T) => string) =>
      list.map((i) => `<option value="${esc(i.id)}"${i.id === chosen ? " selected" : ""}>${esc(label(i))}</option>`).join("");
    app.innerHTML = `${header()}
${mock ? `<p class="mock" role="alert">${t("mock")}</p>` : ""}
<p class="lede">${t("lede")}</p>
<div class="stage">
<figure>${sectionSvg()}<figcaption id="temps" aria-live="polite"></figcaption></figure>
<div class="panel">
<div id="warnings" aria-live="assertive"></div>
<fieldset><legend>${t("improve")}</legend>${[...catalog.measures]
      .sort((a, b) => Number(b.free) - Number(a.free))
      .map(
        (m) =>
          `<label class="measure"><input type="checkbox" value="${esc(m.id)}"${scenario.measures.includes(m.id) ? " checked" : ""}><span>${esc(m.name[lang])}</span>${m.free ? `<em>${t("free")}</em>` : ""}<strong data-why="${esc(m.id)}" role="alert"></strong></label>`,
      )
      .join("")}</fieldset>
<section id="money" aria-live="polite"></section>
<div class="house">
<label>${t("city")}<select name="city">${options(catalog.cities, scenario.city, (c) => c.name)}</select></label>
<label>${t("house")}<select name="house">${options(catalog.houses, scenario.house, (h) => h.name[lang])}</select></label>
<label>${t("heater")}<select name="heater">${options(catalog.heaters, scenario.heater, (h) => h.name[lang])}</select></label>
</div>
</div>
</div>
<details><summary>${t("losses")}</summary><table id="table"></table></details>
<footer><p id="when"></p><h2>${t("sources")}</h2><ul>${catalog.sources
      .map((s) => `<li><a href="${esc(s.url)}" rel="noreferrer">${esc(s.name)}</a>, ${esc(s.date)}${s.assumed ? ` (${t("assumed")})` : ""}</li>`)
      .join("")}</ul></footer>`;
    app.querySelector("svg")!.setAttribute("aria-label", t("drawing"));
    bindLanguage(draw);
    for (const select of app.querySelectorAll("select")) {
      select.addEventListener("change", () => {
        scenario[select.name as "city" | "house" | "heater"] = select.value;
        void update();
      });
    }
    for (const box of app.querySelectorAll<HTMLInputElement>("input[type=checkbox]")) {
      box.addEventListener("change", () => {
        scenario.measures = [...app.querySelectorAll<HTMLInputElement>("input:checked")].map((i) => i.value);
        void update();
      });
    }
    void update();
  };

  const update = async () => {
    const mine = ++latest;
    if (!mock && !(await loadClimate(scenario.city))) return message("engine_failed");
    const [now, base] = await Promise.all([
      ask<Result>({ v: 1, op: "simulate", ...scenario }),
      ask<Result>({ v: 1, op: "simulate", ...scenario, measures: [] }),
    ]);
    if (mine !== latest) return;
    if (!now.ok || !base.ok) return message(!now.ok ? now.error : "engine_failed");
    show(catalog, scenario, now, base);
  };

  draw();
}

const atLeastZero = (r: Range): Range => ({ lo: Math.max(0, r.lo), mid: Math.max(0, r.mid), hi: Math.max(0, r.hi) });

function show(catalog: Catalog, scenario: Scenario, r: Result, base: Result): void {
  const $ = (selector: string) => app.querySelector<HTMLElement>(selector)!;
  const scale = Math.max(...ELEMENTS.map((e) => base.lossW[e].mid));
  for (const e of ELEMENTS) {
    app.querySelector<SVGElement>(`[data-leak="${e}"]`)!.style.setProperty("--k", String(strength(r.lossW[e].mid, scale)));
    app.querySelector(`[data-label="${e}"]`)!.textContent = t(e);
  }
  const house = catalog.houses.find((h) => h.id === scenario.house)!;
  const applied = scenario.measures.filter((m) => !r.blocked.some((b) => b.measure === m));
  app.querySelector("svg")!.classList.toggle("insulated", house.roofInsulationMm > 0 || applied.includes("ceiling-insulation"));
  const heater = catalog.heaters.find((h) => h.id === scenario.heater)!;
  app.querySelector("svg")!.classList.toggle("vented", heater.vented);

  $("#temps").innerHTML = `<span>${t("outside")} <b>${num(r.night.outdoorC, lang)} °C</b></span>
<span>${t("inside")} <b>${range(r.night.indoorC, lang)} °C</b></span><small>${t("night")}</small>`;

  for (const why of app.querySelectorAll<HTMLElement>("[data-why]")) {
    const block = r.blocked.find((b) => b.measure === why.dataset.why);
    why.textContent = block ? `${t("blocked")}. ${block.reason[lang]}` : "";
    why.closest("label")!.classList.toggle("refused", !!block);
  }
  // Warnings for the house as it is stay up: ticking a new heater has not installed it.
  const warnings = new Map([...base.warnings, ...r.warnings].map((w) => [w.code, w]));
  $("#warnings").innerHTML = [...warnings.values()].map((w) => `<p class="${w.severity}">${esc(w.text[lang])}</p>`).join("");

  const money = r.validated && r.monthlyClp;
  $("#money").innerHTML = `${
    money
      ? `<dl><dt>${t("bill")}</dt><dd>${range(money, lang, 0, 1000, "$")}</dd>${
          r.savingClp && applied.length ? `<dt>${t("saving")}</dt><dd>${range(r.savingClp, lang, 0, 1000, "$")}</dd>` : ""
        }</dl>`
      : `<p class="info">${t(r.validated ? "noPrice" : "noMoney")}</p>`
  }<dl>${applied.length ? `<dt>${t("warmer")}</dt><dd>${range(r.warmerC, lang, 1)} °C</dd>` : ""}
<dt>${t("humidity")}</dt><dd>${t(r.humidity.mouldRisk)} <small>${t("rh")}: ${range(r.humidity.indoorRh, lang)} %</small></dd></dl>`;

  $("#table").innerHTML = ELEMENTS.map((e) => `<tr><th scope="row">${t(e)}</th><td>${range(atLeastZero(r.lossW[e]), lang, 0, 10)} W</td></tr>`).join("");
  $("#when").textContent = t("approx").replace("{time}", new Date().toLocaleTimeString(lang === "es" ? "es-CL" : "en-GB", { hour: "2-digit", minute: "2-digit", hourCycle: "h23" }));
}

if (import.meta.env.PROD && "serviceWorker" in navigator) void navigator.serviceWorker.register("./sw.js");
void load();
