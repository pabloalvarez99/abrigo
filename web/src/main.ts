import { workerClient, type Ask } from "./client";
import { ELEMENTS, type Catalog, ANSWERS, FLAMES, type Answer, type Flame, type FlameAnswer, type Lang, type Range, type Result, type Scenario } from "./contract";
import { STRINGS, type Key } from "./i18n";
import { num, range } from "./format";
import { sectionSvg, strength } from "./section";
import "./style.css";

// Listing them here puts every city's weather in the build, so the offline cache holds it.
const weather = import.meta.glob<string>("../../data/climate/*.csv", { query: "?url", import: "default", eager: true });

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

const loaded = new Map<string, Promise<boolean>>();
const ask: Ask = workerClient(() => loaded.clear());

async function load(): Promise<void> {
  app.innerHTML = `<p class="notice">${t("loading")}</p>`;
  const catalog = await ask<Catalog>({ v: 1, op: "catalog" });
  if (!catalog.ok) return message();
  start(catalog);
}

function message(): void {
  app.innerHTML = `${header()}<p class="notice" role="alert">${t("failed")}</p><button type="button" id="retry">${t("retry")}</button>`;
  bindLanguage(message);
  document.querySelector("#retry")!.addEventListener("click", () => void load());
}

/** Keeps the page and what was chosen; only the figures are missing. */
function offerRetry(retry: () => void): void {
  app.querySelector("#money")!.innerHTML = `<p class="notice" role="alert">${t("failed")}</p><button type="button" id="retry">${t("retry")}</button>`;
  app.querySelector("#temps")!.textContent = "";
  app.querySelector("#retry")!.addEventListener("click", retry);
  for (const leak of app.querySelectorAll<SVGElement>("[data-leak]")) leak.style.setProperty("--k", "0");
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
  const city = catalog.cities.find((c) => c.id === "concepcion") ?? first(catalog.cities);
  let chosenHeater = false;
  const scenario: Scenario = {
    city: city.id,
    house: (catalog.houses.find((h) => h.id === "timber") ?? first(catalog.houses)).id,
    heater: city.usualHeater,
    flames: { brazier: "unknown", otherStove: "unknown", gasCooker: "unknown", waterHeater: "unknown" },
    measures: [],
    bills: [],
  };
  let latest = 0;
  let untouched: { key: string; answer: Promise<Answer<Result>> } | null = null;

  const draw = () => {
    const options = <T extends { id: string }>(list: T[], chosen: string, label: (item: T) => string) =>
      list.map((i) => `<option value="${esc(i.id)}"${i.id === chosen ? " selected" : ""}>${esc(label(i))}</option>`).join("");
    app.innerHTML = `${header()}
<p class="lede">${t("lede")}</p>
<div class="stage">
<figure>${sectionSvg()}<figcaption id="temps" aria-live="polite"></figcaption></figure>
<div class="settings">
<label>${t("city")}<select name="city">${options(catalog.cities, scenario.city, (c) => c.name)}</select></label>
<label>${t("house")}<select name="house">${options(catalog.houses, scenario.house, (h) => h.name[lang])}</select></label>
<label>${t("heater")}<select name="heater">${options(catalog.heaters, scenario.heater, (h) => h.name[lang])}</select></label>
<fieldset class="fires"><legend>${t("fires")}</legend>${FLAMES.map(
  (f) => `<label>${t(f)}<select name="${f}">${options(ANSWERS.map((id) => ({ id })), scenario.flames[f], (o) => t(o.id))}</select></label>`,
).join("")}<p>${t("mainOnly")}</p></fieldset>
</div>
<details class="bills"${scenario.bills.length ? " open" : ""}><summary>${t("bills")}</summary><p>${t("billsHelp")}</p>${[6, 7, 8]
      .map((month) => {
        const bill = scenario.bills.find((b) => b.month === month);
        return `<label>${t("month")} ${new Intl.DateTimeFormat(lang, { month: "long" }).format(new Date(2026, month - 1, 1))}<input type="number" inputmode="numeric" min="0" step="1000" data-month="${month}" value="${bill?.clp ?? ""}" placeholder="$"></label>`;
      })
      .join("")}</details>
</div>
<div class="actions">
<div id="warnings" aria-live="assertive"></div>
<fieldset><legend>${t("improve")}</legend>${[...catalog.measures]
      .sort((a, b) => Number(b.free) - Number(a.free))
      .map(
        (m) =>
          `<label class="measure"><input type="checkbox" value="${esc(m.id)}"${scenario.measures.includes(m.id) ? " checked" : ""}><span>${esc(m.name[lang])}</span>${m.free ? `<em>${t("free")}</em>` : ""}<small data-cost="${esc(m.id)}"></small><strong data-why="${esc(m.id)}" role="alert"></strong><button type="button" data-add="${esc(m.id)}" hidden>${t("add")}</button></label>`,
      )
      .join("")}</fieldset>
<section id="money" aria-live="polite"></section>
<button type="button" id="print" disabled>${t("print")}</button>
</div>
</div>
<section id="sheet"></section>
<details><summary>${t("losses")}</summary><table id="table"></table></details>
<footer><p id="when"></p><h2>${t("sources")}</h2><ul id="sources"></ul></footer>`;
    app.querySelector("svg")!.setAttribute("aria-label", t("drawing"));
    bindLanguage(draw);
    for (const select of app.querySelectorAll("select")) {
      select.addEventListener("change", () => {
        if ((FLAMES as readonly string[]).includes(select.name)) scenario.flames[select.name as Flame] = select.value as FlameAnswer;
        else scenario[select.name as "city" | "house" | "heater"] = select.value;
        if (select.name === "heater") chosenHeater = true;
        // Until the person says, assume what most homes in that city use.
        if (select.name === "city" && !chosenHeater) {
          scenario.heater = catalog.cities.find((c) => c.id === scenario.city)!.usualHeater;
          app.querySelector<HTMLSelectElement>("select[name=heater]")!.value = scenario.heater;
        }
        void update();
      });
    }
    for (const box of app.querySelectorAll<HTMLInputElement>("input[type=checkbox]")) {
      box.addEventListener("change", () => {
        scenario.measures = [...app.querySelectorAll<HTMLInputElement>("input:checked")].map((i) => i.value);
        void update();
      });
    }
    for (const input of app.querySelectorAll<HTMLInputElement>("input[data-month]")) {
      input.addEventListener("change", () => {
        scenario.bills = [...app.querySelectorAll<HTMLInputElement>("input[data-month]")]
          .filter((i) => i.value !== "" && Number(i.value) >= 0)
          .map((i) => ({ month: Number(i.dataset.month), clp: Number(i.value) }));
        void update();
      });
    }
    app.querySelector("#print")!.addEventListener("click", () => window.print());
    for (const button of app.querySelectorAll<HTMLButtonElement>("button[data-add]")) {
      button.addEventListener("click", () => {
        const box = app.querySelector<HTMLInputElement>(`input[value="${button.value}"]`)!;
        box.checked = true;
        box.dispatchEvent(new Event("change"));
        box.focus();
      });
    }
    void update();
  };

  const untick = (measure: string) => {
    scenario.measures = scenario.measures.filter((m) => m !== measure);
    const box = app.querySelector<HTMLInputElement>(`input[value="${measure}"]`);
    if (box) box.checked = false;
  };

  const update = async () => {
    const mine = ++latest;
    if (scenario.flames.brazier === "no") untick("remove-brazier");
    if (scenario.flames.otherStove === "no") untick("remove-second-stove");
    if (scenario.flames.waterHeater === "no") untick("water-heater-outside");
    const ready = await loadClimate(scenario.city);
    if (mine !== latest) return;
    if (!ready) return offerRetry(() => void update());
    // The untouched house only changes with the questions, not with the ticked boxes.
    const key = JSON.stringify({ ...scenario, measures: [] });
    if (untouched?.key !== key) untouched = { key, answer: ask<Result>({ v: 1, op: "simulate", ...scenario, measures: [] }) };
    const [now, base] = await Promise.all([ask<Result>({ v: 1, op: "simulate", ...scenario }), untouched.answer]);
    if (!base.ok) untouched = null;
    if (mine !== latest) return;
    if (!now.ok || !base.ok) return offerRetry(() => void update());
    show(catalog, scenario, now, base);
  };

  draw();
}

const atLeastZero = (r: Range): Range => ({ lo: Math.max(0, r.lo), mid: Math.max(0, r.mid), hi: Math.max(0, r.hi) });

function show(catalog: Catalog, scenario: Scenario, r: Result, base: Result): void {
  const $ = <E extends HTMLElement = HTMLElement>(selector: string) => app.querySelector<E>(selector)!;
  const scale = Math.max(...ELEMENTS.map((e) => base.lossW[e].mid));
  for (const e of ELEMENTS) {
    app.querySelector<SVGElement>(`[data-leak="${e}"]`)!.style.setProperty("--k", String(strength(r.lossW[e].mid, scale)));
    app.querySelector(`[data-label="${e}"]`)!.textContent = t(e);
  }
  const applied = r.applied;
  const svg = app.querySelector("svg")!;
  svg.classList.toggle("insulated", applied.includes("ceiling-insulation"));
  svg.style.setProperty("--warm", String(Math.min(1, Math.max(0, (r.night.indoorC.mid - 6) / 14))));
  const heater = catalog.heaters.find((h) => h.id === scenario.heater)!;
  app.querySelector("svg")!.classList.toggle("vented", heater.vented);

  $("#temps").innerHTML = `<span>${t("outside")} <b>${num(r.night.outdoorC, lang)} °C</b></span>
<span>${t("inside")} <b>${range(r.night.indoorC, lang)} °C</b></span>
<span class="bill">${r.validated && r.monthlyClp ? `${t("billShort")} <b>${range(r.monthlyClp, lang, 0, 1000, "$")}</b>` : ""}</span><small>${t("night")}</small>`;

  for (const why of app.querySelectorAll<HTMLElement>("[data-why]")) {
    const block = r.blocked.find((b) => b.measure === why.dataset.why);
    why.textContent = block ? `${t("blocked")}. ${block.reason[lang]}` : "";
    why.closest("label")!.classList.toggle("refused", !!block);
  }
  for (const button of app.querySelectorAll<HTMLButtonElement>("button[data-add]")) {
    const add = r.blocked.find((b) => b.measure === button.dataset.add)?.add;
    button.hidden = !add;
    button.value = add ?? "";
  }
  // Nothing to take out if the person says there is none.
  const absent: Record<string, Flame> = { "remove-brazier": "brazier", "remove-second-stove": "otherStove", "water-heater-outside": "waterHeater" };
  for (const [measure, flame] of Object.entries(absent)) {
    const box = app.querySelector<HTMLInputElement>(`input[value="${measure}"]`)!;
    box.closest("label")!.hidden = scenario.flames[flame] === "no";
  }
  for (const cost of app.querySelectorAll<HTMLElement>("[data-cost]")) {
    const price = r.costs[cost.dataset.cost!];
    const free = catalog.measures.find((m) => m.id === cost.dataset.cost)!.free;
    cost.textContent = price ? `${t(free ? "ifBought" : "costs")} ${range(price, lang, 0, 1000, "$")}` : "";
  }
  // Warnings for the house as it is stay up: ticking a new heater has not installed it.
  const warnings = new Map([...base.warnings, ...r.warnings].map((w) => [w.code, w]));
  $("#warnings").innerHTML = [...warnings.values()].map((w) => `<p class="${w.severity}">${esc(w.text[lang])} <a href="${esc(w.url)}" rel="noreferrer">${t("guide")}</a></p>`).join("");

  const money = r.validated && r.monthlyClp;
  // "The same fuel as today" can overshoot any comfortable room: past 22 °C, say that instead of a figure.
  const warmer = base.night.indoorC.mid + r.warmerC.mid > 22 ? t("enough") : `${range(r.warmerC, lang, 1)} °C`;
  let saved = "";
  if (money && r.savingClp && applied.length) {
    const { lo, mid, hi } = r.savingClp;
    // A plan can cost more to run (more air coming in): say so instead of "saving -$".
    if (hi <= 0 && lo < 0) saved = `<dt>${t("more")}</dt><dd>${range({ lo: -hi, mid: -mid, hi: -lo }, lang, 0, 1000, "$")}</dd>`;
    else saved = `<dt>${t("saving")}</dt><dd>${range({ lo: Math.max(0, lo), mid: Math.max(0, mid), hi }, lang, 0, 1000, "$")}</dd>`;
  }
  $("#money").innerHTML = `${
    money
      ? `<dl><dt>${t("bill")}</dt><dd>${range(money, lang, 0, 1000, "$")}<small>${t("schedule")}${r.calibrated ? ` ${t("calibrated")}` : ""}${r.priceAssumed ? ` ${t("priceAssumed")}` : ""}</small></dd>${saved}</dl>`
      : `<p class="info">${t(r.validated ? "noPrice" : "noMoney")}</p>`
  }<dl>${applied.length ? `<dt>${t("warmer")}</dt><dd>${warmer}</dd>` : ""}
<dt>${t("energy")}</dt><dd>${range(r.monthlyKwh, lang, 0, 10)} kWh</dd>
<dt>${t("humidity")}</dt><dd>${t(r.humidity.mouldRisk)} <small>${t("rh")}: ${range(r.humidity.indoorRh, lang)} %</small></dd></dl>`;

  $("#table").innerHTML = ELEMENTS.map((e) => `<tr><th scope="row">${t(e)}</th><td>${range(atLeastZero(r.lossW[e]), lang, 0, 10)} W</td></tr>`).join("");
  const names = (id: string) => esc(catalog.measures.find((m) => m.id === id)!.name[lang]);
  $<HTMLButtonElement>("#print").disabled = !applied.length;
  $("#sheet").innerHTML = `<h2>abrigo — ${t("sheet")}</h2>
<p>${esc(catalog.cities.find((c) => c.id === scenario.city)!.name)} · ${esc(catalog.houses.find((h) => h.id === scenario.house)!.name[lang])} · ${new Date().toLocaleDateString(lang === "es" ? "es-CL" : "en-GB")}</p>
<ol>${applied.map((id) => `<li>${names(id)}${r.costs[id] ? `: ${range(r.costs[id], lang, 0, 1000, "$")}` : ""}</li>`).join("")}</ol>
${[...base.warnings, ...r.warnings].filter((w, i, all) => w.severity === "danger" && all.findIndex((o) => o.code === w.code) === i).map((w) => `<p><b>${esc(w.text[lang])}</b></p>`).join("")}
<p>${t("quote")}</p>`;

  $("#sources").innerHTML = r.sources
    .map((s) => `<li><a href="${esc(s.url)}" rel="noreferrer">${esc(s.name)}</a>, ${esc(s.date)}${s.assumed ? ` (${t("estimated")})` : ""}</li>`)
    .join("");
  $("#when").textContent = t("approx").replace("{time}", new Date().toLocaleTimeString(lang === "es" ? "es-CL" : "en-GB", { hour: "2-digit", minute: "2-digit", hourCycle: "h23" }));
}

if (import.meta.env.PROD && "serviceWorker" in navigator) void navigator.serviceWorker.register("./sw.js");
void load();
