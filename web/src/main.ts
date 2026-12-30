import { workerClient, type Ask } from "./client";
import { ELEMENTS, type Catalog, ANSWERS, FLAMES, HEATS, PRESENT, type Present, type Heats, type Answer, type Flame, type FlameAnswer, type Lang, type Range, type Result, type Scenario, STOVES, RESTS } from "./contract";
import { STRINGS, type Key } from "./i18n";
import { num, range } from "./format";
import { sectionSvg, strength } from "./section";
import { BRAZIER_OUT, FIRST_LINE, flueAfter, flueBlocks, forEngine, heating, inCatalog, lifeCodes, lifeLines, needsFirstLine, NONE, OPEN, OWN_SLEEP, saidAlready, stoveAsked, stoveMissing, unanswered, UNKNOWN, UNVENTED, WARNINGS } from "./life";
import { LEAVE, STAY_OUT } from "./symptoms";
import { ICONS, STOVE_DRAWINGS } from "./icons";
import { arrange, dearer, excuse, groupOf, type Appraised, type Group, type Placed, type Ranked } from "./rank";
import { SOURCES_ES } from "./sources";
import "./style.css";
import { checkFlueBefore, REPLACES, SEALS } from "./sheet";

// Listing them here puts every city's weather in the build, so the offline cache holds it.
const weather = import.meta.glob<string>("../../data/climate/*.csv", { query: "?url", import: "default", eager: true });

const csvs = new Map<string, Promise<string | null>>();
function csv(city: string): Promise<string | null> {
  let text = csvs.get(city);
  if (!text) {
    text = fetch(weather[`../../data/climate/${city}.csv`]!)
      .then((r) => (r.ok ? r.text() : null))
      .catch(() => null);
    csvs.set(city, text);
    // A failed download may work on the next try.
    void text.then((ok) => ok ?? csvs.delete(city));
  }
  return text;
}

/** One worker and the weather it has been given. */
function engine(): { ask: Ask; loadClimate: (city: string) => Promise<boolean> } {
  const loaded = new Map<string, Promise<boolean>>();
  const ask: Ask = workerClient(() => loaded.clear());
  const loadClimate = (city: string) => {
    let done = loaded.get(city);
    if (!done) {
      done = csv(city).then(async (text) => !!text && (await ask({ v: 1, op: "climate", city, csv: text })).ok);
      loaded.set(city, done);
      void done.then((ok) => ok || loaded.delete(city));
    }
    return done;
  };
  return { ask, loadClimate };
}

/** Answers what the person taps. */
const { ask, loadClimate } = engine();
// «What to fix first» is many independent runs: spread them over other cores.
const helpers = Array.from({ length: Math.min(4, Math.max(1, (navigator.hardwareConcurrency || 2) - 1)) }, engine);

const app = document.querySelector<HTMLElement>("#app")!;
let lang: Lang = navigator.language.startsWith("en") ? "en" : "es";
const t = (key: Key) => STRINGS[lang][key];

const esc = (s: string) => s.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

/** What the person has marked about fire and heating; it outlives a failed or slow engine. */
const marked: { flames: Scenario["flames"]; heater: string | null; rest: string; woodStove: string } = {
  flames: { brazier: "", otherStove: "", gasCooker: "", waterHeater: "", vents: "", coAlarm: "", flueChecked: "" },
  heater: null,
  rest: "",
  woodStove: "",
};

const answerName = (id: FlameAnswer) => t(id || "unanswered");
const linkName = (code: string) => t(OWN_SLEEP.includes(code) ? "relatedPage" : "guide");
const restOptions = () => [{ id: "", name: t("unanswered") }, ...RESTS.map((id) => ({ id, name: t(`rest-${id}` as Key) }))];

// The house stays in view only while improvements are being tried: over a question it hides the words.
for (const type of ["focusin", "change"]) {
  app.addEventListener(type, (event) => app.querySelector(".stage")?.classList.toggle("trying", !!(event.target as Element).closest(".actions")));
}

/** To the stove's drawing, which may be screens below. */
app.addEventListener("click", (event) => {
  if (!(event.target as Element).closest("#to-stove")) return;
  const question = [...app.querySelectorAll<HTMLElement>("[name=woodStove]")].find((q) => q.checkVisibility());
  question?.focus({ preventScroll: true });
  question?.scrollIntoView({ block: "center" });
});

const noStove = (): boolean => stoveMissing(marked.heater ?? "", marked.rest, marked.flames.flueChecked, marked.woodStove);
/** Why nothing is closed while the drawing is missing: the question by its own words. */
const whichStove = (): string => `${t("stoveMissing")} «${t("whichStove")}»`;

/** The engine's reason first, a brazier's above all; then the question that is missing. */
const whyNot = (reason: string): string => (noStove() ? `${reason}\n${whichStove()}` : reason);
/** A paragraph for each reason: together they did not fit under the house on a phone. */
const paragraphs = (text: string): string => text.split("\n").filter(Boolean).map((x) => `<span>${esc(x)}</span>`).join(" ");

/** Puts up the warnings for what is marked, at once and without calculating. */
function showLife(heater: string): void {
  const say = (code: string, text = WARNINGS[code]!.text[lang]) => `<p data-code="${code}">${esc(text)} <a href="${esc(WARNINGS[code]!.url)}" rel="noreferrer">${linkName(code)}</a></p>`;
  const codes = lifeCodes(marked.flames, heater, marked.woodStove, marked.rest);
  // The symptoms once, first: said inside each warning, one of them was taller than a phone.
  const lines = (which: string[]) => lifeLines(which, lang).map(({ code, text }) => (code === FIRST_LINE || code === BRAZIER_OUT ? `<p data-code="${code}">${dial(text)}</p>` : say(code, text))).join("");
  app.querySelector("#life")!.innerHTML = lines(codes);
  if (flueBlocks(marked.flames.flueChecked, heater)) app.querySelector("#life")!.insertAdjacentHTML("beforeend", `<p data-code="flue-unchecked">${t(codes.length ? "flueNotEnough" : "flueFirst")}</p>`);
  // While something is unanswered: a calm note, with every life warning one tap away.
  const box = app.querySelector<HTMLElement>("#unasked")!;
  const open = box.querySelector("details")?.open;
  const all = () => `<p><b>${t("monoxide")}</b></p>${lines(Object.keys(WARNINGS))}`;
  box.innerHTML = unanswered(marked.flames, heater, marked.rest)
    ? `<p>${t("unasked")}</p><details${open ? " open" : ""}><summary>${t("readFirst")}</summary>${all()}</details><div class="onpaper"><p><b>${t("readFirst")}</b></p>${all()}</div>`
    : "";
  if (noStove()) box.insertAdjacentHTML("beforeend", `<p data-code="stove-missing">${esc(whichStove())}</p><button type="button" id="to-stove">${t("toStove")}</button>`);
}

const WARNS: Record<string, string> = { brazier: "co-brazier", otherStove: "co-second-stove", waterHeater: "co-water-heater", gasCooker: "gas-cooker" };

/** An answer that brings a warning brings it into view: the question may be a screen below it. */
function reveal(question: string, answer: string): void {
  // The brazier's short order goes on top: out, even if nobody feels ill, and both numbers.
  if ((question === "brazier" && ["yes", UNKNOWN].includes(answer)) || (question === "heater" && answer === "brazier")) app.querySelector(`#life [data-code="${BRAZIER_OUT}"]`)?.scrollIntoView({ block: "start" });
  else if ((question === "heater" && [...UNVENTED, UNKNOWN].includes(answer)) || (question === "woodStove" && OPEN.includes(answer))) app.querySelector("#life")!.scrollIntoView({ block: "start" });
  else if (question === "flueChecked") app.querySelector('#life [data-code="flue-unchecked"]')?.scrollIntoView({ block: "nearest" });
  else if (answer === "yes" || answer === UNKNOWN) {
    // Leaving the house is read before how to use the stove: the view starts at the symptoms.
    const first = needsFirstLine(WARNS[question], lang) && app.querySelector(`#life [data-code="${FIRST_LINE}"]`);
    if (first) first.scrollIntoView({ block: "start" });
    else app.querySelector(`#life [data-code="${WARNS[question]}"]`)?.scrollIntoView({ block: "nearest" });
  }
}

/** Every heater, by the names of the catalog, for when there is no engine to ask. */
const HEATER_IDS = ["wood", "lpg", "kerosene", "electric", "pellet", "lpg-flued", "brazier"] as const;

/** Another heater or another stove: the installer's visit was for the one before. */
function forgetFlue(before: string, now: string): void {
  marked.flames.flueChecked = flueAfter(marked.flames.flueChecked, before, now);
  app.querySelector<HTMLSelectElement>("[name=flueChecked]")!.value = marked.flames.flueChecked;
}

/** Shows the follow-up questions that the answers so far call for. */
function followUps(heater: string, rest: string): void {
  const heating = heater === NONE ? rest : heater;
  const box = (id: string, shown: boolean) => (app.querySelector<HTMLElement>(id)!.hidden = !shown);
  box("#rest-ask", heater === NONE);
  const route = stoveAsked(heater, rest, marked.flames.flueChecked);
  box("#stove-early", route || (["", "wood", UNKNOWN].includes(heating) && heater !== UNKNOWN));
  box("#flue", route || (["", "wood", "pellet", "lpg-flued", UNKNOWN].includes(heating) && heater !== UNKNOWN));
  box("#gas", marked.flames.gasCooker !== "no");
}

/** The questions a warning depends on, for while there is no engine to draw the page. */
function early(body: string): void {
  const select = (name: string, label: string, options: { id: string; name: string }[], chosen: string) =>
    `<label>${label}<select name="${name}" autocomplete="off">${options.map((o) => `<option value="${o.id}"${o.id === chosen ? " selected" : ""}>${o.name}</option>`).join("")}</select></label>`;
  const flame = (f: Flame | Present | "flueChecked") => select(f, t(f), ANSWERS.map((id) => ({ id, name: answerName(id) })), marked.flames[f]);
  const heaters = [{ id: "", name: t("unanswered") }, { id: NONE, name: t("noneUnvented") }, ...HEATER_IDS.map((id) => ({ id, name: t(`heater-${id}` as Key) })), { id: UNKNOWN, name: t("dontKnowHeater") }];
  const stoves = [{ id: "", name: t("unanswered") }, ...[...STOVES, UNKNOWN].map((id) => ({ id, name: t(`stove-${id}` as Key) }))];
  app.innerHTML = `${header()}
<section id="life" role="alert"></section>
<section id="unasked"></section>
${body}
<fieldset class="fires"><legend>${t("fires")}</legend>${FLAMES.map(flame).join("")}<div id="gas">${PRESENT.map(flame).join("")}</div>${select("heater", t("heater"), heaters, marked.heater ?? "")}<div id="rest-ask">${select("rest", t("restAsk"), restOptions(), marked.rest)}</div><div id="stove-early">${select("woodStove", t("whichStove"), stoves, marked.woodStove)}</div><div id="flue">${flame("flueChecked")}</div></fieldset>`;
  for (const s of app.querySelectorAll("select")) {
    s.addEventListener("change", () => {
      const before = heating(marked.heater ?? "", marked.rest), drawn = marked.woodStove;
      if (s.name === "heater") marked.heater = s.value || null;
      else if (s.name === "rest") marked.rest = s.value;
      else if (s.name === "woodStove") marked.woodStove = s.value;
      else marked.flames[s.name as Flame] = s.value as FlameAnswer;
      forgetFlue(before, heating(marked.heater ?? "", marked.rest));
      forgetFlue(drawn, marked.woodStove);
      followUps(marked.heater ?? "", marked.rest);
      showLife(marked.heater ?? "");
      reveal(s.name, s.value);
    });
  }
  followUps(marked.heater ?? "", marked.rest);
  showLife(marked.heater ?? "");
}

async function load(): Promise<void> {
  const loading = () => {
    early(`<p class="notice">${t("loading")}</p>`);
    bindLanguage(loading);
  };
  loading();
  const catalog = await ask<Catalog>({ v: 1, op: "catalog" });
  if (!catalog.ok) return message();
  start(catalog);
}

function message(): void {
  early(`<p class="notice" role="alert">${t("failed")}</p><button type="button" id="retry">${t("retry")}</button>`);
  bindLanguage(message);
  document.querySelector("#retry")!.addEventListener("click", () => void load());
}

/** Keeps the page and what was chosen; only the figures are missing. */
function offerRetry(retry: () => void): void {
  app.querySelector("#money")!.innerHTML = `<p class="notice" role="alert">${t("failed")}</p><button type="button" id="retry">${t("retry")}</button>`;
  app.querySelector("#temps")!.textContent = "";
  // The retry button lives where the figures go.
  app.querySelector<HTMLElement>("#money")!.hidden = false;
  // Advice worked out for other answers can be dangerous for these: none stays.
  // Warnings already up stay: they only ever ask for care.
  const air = app.querySelector<HTMLElement>("#air")!;
  if (!air.firstChild) air.innerHTML = `<h2>${t("airTitle")}</h2><p class="sos">${t("emergency")}</p>`;
  for (const id of ["#now", "#notes", "#ranking", "#sheet"]) app.querySelector(id)!.textContent = "";
  for (const id of ["#top", "#rest"]) app.querySelector<HTMLElement>(id)!.hidden = true;
  app.querySelector<HTMLButtonElement>("#print")!.disabled = true;
  app.querySelector("#retry")!.addEventListener("click", retry);
  for (const leak of app.querySelectorAll<SVGElement>("[data-leak]")) leak.style.setProperty("--k", "0");
}

/** The emergency number, to be tapped. */
const dial = (text: string) => text.replace(/\b13[12]\b/g, '<a href="tel:$&">$&</a>');

function header(): string {
  document.documentElement.lang = lang;
  document.title = `abrigo — ${t("title")}`;
  return `<header><p class="brand">abrigo</p><button type="button" id="lang" lang="${lang === "es" ? "en" : "es"}">${t("other")}</button><h1>${t("title")}</h1><p class="ill">${dial(LEAVE[lang])}</p><p class="ill">${STAY_OUT[lang]}</p></header>`;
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
  const scenario: Scenario = {
    city: city.id,
    house: (catalog.houses.find((h) => h.id === "timber") ?? first(catalog.houses)).id,
    heater: marked.heater ?? "",
    rest: marked.rest,
    woodStove: marked.woodStove,
    flames: marked.flames,
    measures: [],
    bills: [],
    heats: "part",
  };
  const usual = () => catalog.cities.find((c) => c.id === scenario.city)!.usualHeater;
  const told = (s: Scenario) => forEngine(s, usual());
  /** The two questions only make sense for what may be burning. */
  const ask2 = () => {
    const heater = catalog.heaters.find((h) => h.id === inCatalog(told(scenario).heater))!;
    // Name what heats first: the stove and its flue come after.
    const unnamed = scenario.heater === NONE && (!scenario.rest || scenario.rest === UNKNOWN);
    app.querySelector<HTMLElement>("#rest-ask")!.hidden = scenario.heater !== NONE;
    const route = stoveAsked(scenario.heater, scenario.rest, scenario.flames.flueChecked);
    app.querySelector<HTMLElement>("#stove")!.hidden = !route && (unnamed || heater.id !== "wood");
    app.querySelector<HTMLElement>("#flue")!.hidden = !route && (unnamed || !(heater.combustion && heater.vented));
  };
  let latest = 0;
  let untouched: { key: string; answer: Promise<Answer<Result>> } | null = null;
  let ranking: { key: string; list: Promise<Ranked[] | null> } | null = null;

  /** The answers the figures on screen were worked out for. */
  let shownFor: string | null = null;

  /** Takes away everything said about another house; `show` and `place` bring it back. */
  const blank = () => {
    for (const id of ["#top", "#rest", "#now", "#money"]) app.querySelector<HTMLElement>(id)!.hidden = true;
    for (const id of ["#notes", "#temps", "#ranking"]) app.querySelector(id)!.textContent = "";
    for (const leak of app.querySelectorAll<SVGElement>("[data-leak]")) leak.style.setProperty("--k", "0");
    for (const id of ["#summer-body", "#room-body"]) {
      const body = app.querySelector<HTMLElement>(id);
      if (!body) continue;
      body.textContent = "";
      delete body.dataset.key;
    }
    app.querySelector("#ranking")!.textContent = t("ranking");
  };

  const draw = () => {
    shownFor = null;
    const options = <T extends { id: string }>(list: T[], chosen: string, label: (item: T) => string) =>
      list.map((i) => `<option value="${esc(i.id)}"${i.id === chosen ? " selected" : ""}>${esc(label(i))}</option>`).join("");
    app.innerHTML = `${header()}
<section id="life" role="alert"></section>
<section id="unasked"></section>
<div id="now"></div>
<p class="lede">${t("lede")}</p>
<p class="caveat">${t("caveat")}</p>
<div id="notes" aria-live="polite"></div>
<div class="stage">
<div class="center">
<figure>${sectionSvg()}<figcaption id="temps" aria-live="polite"></figcaption></figure>
<section id="air" aria-live="polite"></section>
</div>
<fieldset class="fires"><legend>${t("fires")}</legend>${FLAMES.map(
  (f) => `<label><span class="icons">${ICONS[f]}</span>${t(f)}<select name="${f}" autocomplete="off">${options(ANSWERS.map((id) => ({ id })), scenario.flames[f], (o) => answerName(o.id))}</select></label>`,
).join("")}<div id="gas">${PRESENT.map(
  (f) => `<label>${t(f)}<select name="${f}" autocomplete="off">${options(ANSWERS.map((id) => ({ id })), scenario.flames[f], (o) => answerName(o.id))}</select></label>`,
).join("")}</div><p>${t("mainOnly")}</p></fieldset>
<div class="actions">
<h2 class="best">${t("best")}</h2>
<p id="ranking" role="status"></p>
<div id="top"></div>
<details id="rest"><summary>${t("rest")}</summary>${(["free", "cheap", "works"] as const)
      .map((g) => `<fieldset data-group="${g}"><legend>${t(groupName[g])}</legend></fieldset>`)
      .join("")}</details>
<section id="money" aria-live="polite"></section>
<button type="button" id="print" disabled>${t("print")}</button>
</div>
<div class="settings">
<label>${t("city")}<select name="city">${options(catalog.cities, scenario.city, (c) => c.name)}</select></label>
<label>${t("house")}<select name="house">${options(catalog.houses, scenario.house, (h) => h.name[lang])}</select></label>
<label>${t("heater")}<select name="heater" autocomplete="off">${options([{ id: "", name: t("unanswered") }, { id: NONE, name: t("noneUnvented") }, ...catalog.heaters.map((h) => ({ id: h.id, name: h.name[lang] })), { id: UNKNOWN, name: t("dontKnowHeater") }], scenario.heater, (h) => h.name)}</select></label>
<div id="rest-ask"><label>${t("restAsk")}<select name="rest" autocomplete="off">${options(restOptions(), scenario.rest, (o) => o.name)}</select></label></div>
<fieldset id="stove"><legend>${t("whichStove")}</legend><p>${t("whyStove")}</p>${[...STOVES, "pellet", UNKNOWN]
      .map((id) => `<label><input type="radio" name="woodStove" value="${id}" autocomplete="off"${scenario.woodStove === id ? " checked" : ""}>${STOVE_DRAWINGS[id]}<span>${t(`stove-${id}` as Key)}</span></label>`)
      .join("")}<p>${t("labValue")}</p></fieldset>
<div id="flue"><label>${t("flueChecked")}<select name="flueChecked" autocomplete="off">${options(ANSWERS.map((id) => ({ id })), scenario.flames.flueChecked, (o) => answerName(o.id))}</select></label><p>${t("whyFlue")}</p></div>
<label>${t("heats")}<select name="heats">${options(HEATS.map((id) => ({ id })), scenario.heats, (o) => t(o.id))}</select></label>
<details class="bills"${scenario.bills.length ? " open" : ""}><summary>${t("bills")}</summary><p>${t("billsHelp")}</p>${[6, 7, 8]
      .map((month) => {
        const bill = scenario.bills.find((b) => b.month === month);
        return `<label>${t("month")} ${new Intl.DateTimeFormat(lang, { month: "long" }).format(new Date(2026, month - 1, 1))}<input type="number" inputmode="numeric" min="0" step="1000" data-month="${month}" value="${bill?.clp ?? ""}" placeholder="$"></label>`;
      })
      .join("")}</details>
</div>
</div>
<section id="sheet"></section>
<details><summary>${t("losses")}</summary><table id="table"></table></details>
<details id="trust"><summary>${t("trust")}</summary><p>${t("checked")}</p><p>${t("realHomes")}</p></details>
<footer><p id="when"></p><h2>${t("sources")}</h2><ul id="sources"></ul>
<p><a href="./LICENSE.txt">${t("license")}</a> · <a href="./THIRD_PARTY.txt">${t("thirdParty")}</a></p></footer>`;
    app.querySelector("svg")!.setAttribute("aria-label", t("drawing"));
    for (const m of catalog.measures) {
      const card = document.createElement("label");
      card.className = "measure";
      card.dataset.id = m.id;
      // A screen reader names the box by the measure; the figures are its description.
      const id = esc(m.id);
      card.innerHTML = `<strong data-why="${id}" id="why-${id}" role="alert"></strong><strong data-first id="first-${id}"></strong><input type="checkbox" value="${id}" aria-labelledby="name-${id}" aria-describedby="why-${id} first-${id} gain-${id} cost-${id}"${scenario.measures.includes(m.id) ? " checked" : ""}><span id="name-${id}">${esc(m.name[lang])}</span>${m.free ? `<em>${t("free")}</em>` : ""}<small data-gain id="gain-${id}"></small><small data-cost id="cost-${id}"></small><button type="button" data-add="${esc(m.id)}" hidden>${t("add")}</button>`;
      app.querySelector(`[data-group="${m.free ? "free" : "works"}"]`)!.append(card);
    }
    bindLanguage(draw);
    for (const select of app.querySelectorAll("select")) {
      select.addEventListener("change", () => {
        const before = heating(scenario.heater, scenario.rest);
        if (([...FLAMES, ...PRESENT, "flueChecked"] as string[]).includes(select.name)) scenario.flames[select.name as Flame] = select.value as FlameAnswer;
        else if (select.name === "heats") scenario.heats = select.value as Heats;
        else scenario[select.name as "city" | "house" | "heater" | "rest"] = select.value;
        // Kept for the warnings if the engine fails from here on.
        if (select.name === "heater") marked.heater = select.value;
        if (select.name === "rest") marked.rest = select.value;
        forgetFlue(before, heating(scenario.heater, scenario.rest));
        // The warnings go up now; the figures may take a while, or never come.
        showLife(scenario.heater);
        reveal(select.name, select.value);
        ask2();
        void update();
      });
    }
    for (const box of app.querySelectorAll<HTMLInputElement>("input[type=checkbox]")) {
      box.addEventListener("change", () => {
        scenario.measures = [...app.querySelectorAll<HTMLInputElement>("input[type=checkbox]:checked")].map((i) => i.value);
        void update();
      });
    }
    for (const radio of app.querySelectorAll<HTMLInputElement>("input[name=woodStove]")) {
      radio.addEventListener("change", () => {
        // Pellet is not a wood stove: it is another way of heating.
        if (radio.value === "pellet") {
          const heater = app.querySelector<HTMLSelectElement>("select[name=heater]")!;
          heater.value = "pellet";
          heater.dispatchEvent(new Event("change"));
          return;
        }
        forgetFlue(scenario.woodStove, radio.value);
        scenario.woodStove = marked.woodStove = radio.value;
        showLife(scenario.heater);
        if (OPEN.includes(radio.value)) app.querySelector("#life")!.scrollIntoView({ block: "start" });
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
    showLife(scenario.heater);
    ask2();
    void update();
  };

  const untick = (measure: string) => {
    scenario.measures = scenario.measures.filter((m) => m !== measure);
    const box = app.querySelector<HTMLInputElement>(`input[value="${measure}"]`);
    if (box) box.checked = false;
  };

  const update = async () => {
    const mine = ++latest;
    // Nothing to print until the figures for these answers are in.
    app.querySelector<HTMLButtonElement>("#print")!.disabled = true;
    app.querySelector("#sheet")!.textContent = "";
    // Changed answers make another house; a ticked box only dims what is there until the new figures are in.
    const answers = JSON.stringify({ ...scenario, measures: [] });
    if (answers !== shownFor) {
      shownFor = answers;
      blank();
    } else for (const id of ["#temps", "#money"]) app.querySelector(id)!.textContent = "";
    if (scenario.flames.brazier === "no") untick("remove-brazier");
    if (scenario.flames.otherStove === "no") untick("remove-second-stove");
    if (scenario.flames.waterHeater === "no") untick("water-heater-outside");
    const ready = await loadClimate(scenario.city);
    if (mine !== latest) return;
    if (!ready) return offerRetry(() => void update());
    // The untouched house only changes with the questions, not with the ticked boxes.
    const key = JSON.stringify({ ...scenario, measures: [] });
    if (untouched?.key !== key) untouched = { key, answer: ask<Result>({ v: 1, op: "simulate", ...told(scenario), measures: [] }) };
    const [now, base] = await Promise.all([ask<Result>({ v: 1, op: "simulate", ...told(scenario) }), untouched.answer]);
    if (!base.ok) untouched = null;
    if (mine !== latest) return;
    if (!now.ok || !base.ok) return offerRetry(() => void update());
    show(catalog, scenario, now, base);
    void prioritise(key, base);
  };

  const keyNow = () => JSON.stringify({ ...scenario, measures: [] });

  /** Tries every measure on its own. `null` when an engine failed or the questions changed meanwhile. */
  const tryAll = async (key: string, lead: Result["lead"]): Promise<Ranked[] | null> => {
    const asked = told(structuredClone(scenario));
    const queue = catalog.measures.filter((m) => !app.querySelector<HTMLElement>(`[data-id="${m.id}"]`)!.hidden);
    const list: Appraised[] = [];
    let failed = false;
    await Promise.all(
      helpers.map(async (helper) => {
        for (let m = queue.shift(); m && !failed; m = queue.shift()) {
          const one = (await helper.loadClimate(asked.city)) ? await helper.ask<Appraised>({ v: 1, op: "appraise", ...asked, measure: m.id }) : null;
          // A newer pass is on its way: stop using the cores for this one.
          if (!one?.ok || key !== keyNow()) failed = true;
          else list.push(one);
        }
      }),
    );
    if (failed) return null;
    const placed = await ask<{ order: Placed[] }>({ v: 1, op: "order", lead, items: list });
    return placed.ok ? arrange(list, placed.order) : null;
  };

  const prioritise = async (key: string, base: Result) => {
    const status = app.querySelector("#ranking")!;
    if (ranking?.key !== key) {
      status.textContent = t("ranking");
      // Figures from the previous answers would be wrong now.
      for (const stale of app.querySelectorAll("[data-gain], [data-cost], [data-first]")) stale.textContent = "";
      ranking = { key, list: tryAll(key, base.lead) };
    }
    const mine = ranking;
    const list = await mine.list;
    if (!list && ranking === mine) ranking = null;
    if (key !== keyNow()) return;
    // The cards come back with this house's figures, or bare if ranking failed: they can still be ticked.
    for (const id of ["#top", "#rest"]) app.querySelector<HTMLElement>(id)!.hidden = false;
    if (!list) return void (status.textContent = t("failed"));
    place(catalog, scenario, list, base);
  };

  draw();
}

const groupName: Record<Group, Key> = { free: "groupFree", cheap: "groupCheap", works: "groupWorks" };

const URGENCY = ["co-indoors", "co-brazier", "co-water-heater", "co-second-stove", "cold-home", "no-extractor-flue", "gas-cooker", "flued-fire", "no-extractor"];
/** The measures that take a flame out of the house, and the question each depends on. */
const REMOVES: Record<string, Flame> = { "remove-brazier": "brazier", "remove-second-stove": "otherStove", "water-heater-outside": "waterHeater" };

const urgency = (code: string) => (URGENCY.indexOf(code) + URGENCY.length + 1) % (URGENCY.length + 1);

/**
 * Before an answer, nothing that covers a window is offered, and no flame is taken out that nobody
 * said is there. A class, not `hidden`: every card is still worked out. Says whether something is left
 * to answer.
 */
function offer(scenario: Scenario): boolean {
  const asked: (Flame | Present)[] = [...FLAMES, ...(scenario.flames.gasCooker !== "no" ? PRESENT : [])];
  // «I do not know» is an answer, taken as the worst: only what is left blank is asked for.
  const undecided = asked.some((f) => !scenario.flames[f]) || unanswered(scenario.flames, scenario.heater, scenario.rest);
  for (const card of app.querySelectorAll<HTMLElement>(".measure")) {
    const id = card.dataset.id!;
    const flame = REMOVES[id];
    card.classList.toggle("unsaid", id === "night-curtains" ? undecided : !!flame && (!scenario.flames[flame] || scenario.flames[flame] === "no"));
  }
  return undecided;
}

/** Moves the cards: the three best up top, the rest folded in their groups, best first. */
function place(catalog: Catalog, scenario: Scenario, list: Ranked[], base: Result): void {
  // Dangers first, whatever they cost; then the three that yield most.
  // Taking something out goes up top once the person says it is there; until then the warnings cover it.
  const dangers = list.filter((x) => x.worth && x.kind === "safety" && (!REMOVES[x.id] || scenario.flames[REMOVES[x.id]!] === "yes"));
  const best = list.filter((x) => x.worth && x.kind === "saving").slice(0, 3);
  const undecided = offer(scenario);
  for (const item of list) {
    const card = app.querySelector<HTMLElement>(`[data-id="${item.id}"]`)!;
    const gain: string[] = [];
    if (item.saving && item.saving.mid >= 500) gain.push(`${t("saves")} ${range({ lo: Math.max(0, item.saving.lo), mid: item.saving.mid, hi: item.saving.hi }, lang, 0, 1000, "$")}`);
    else if (item.worth && item.kind === "saving") gain.push(t("noSaving"));
    if (item.warmer.mid >= 0.2) gain[base.lead === "warmth" ? "unshift" : "push"](base.night.indoorC.mid + item.warmer.mid > 22 ? t("enough") : `${t("warms")} ${range(item.warmer, lang, 1)} °C`);
    // A measure that raises the bill says by how much, and promises nothing else.
    if (dearer(item)) {
      const { lo, mid, hi } = item.saving!;
      gain.splice(0, gain.length, t("spendsMore").replace("{clp}", range({ lo: -hi, mid: -mid, hi: -lo }, lang, 0, 1000, "$")));
    }
    if (item.kind === "safety" && item.needed) gain.unshift(t("forSafety"));
    card.querySelector("[data-gain]")!.textContent = item.refused ? "" : item.worth || (dearer(item) && item.kind === "saving") ? gain.join(" · ") : t(excuse(item));
    const needs = item.needs.map((id) => catalog.measures.find((m) => m.id === id)!.name[lang]).join("; ");
    card.querySelector("[data-cost]")!.textContent = [
      item.cost ? `${t("costs")} ${range(item.cost, lang, 0, 1000, "$")}.` : "",
      item.ifBought ? `${t("ifBought")} ${range(item.ifBought, lang, 0, 1000, "$")}.` : "",
    ].join(" ").trim();
    card.querySelector("[data-first]")!.textContent = needs && !item.refused ? `${t("withThese")} ${needs}.` : "";
    const free = catalog.measures.find((m) => m.id === item.id)!.free;
    card.classList.toggle("elsewhere", item.notHere);
    // A refused card says why before anyone ticks it.
    if (item.refused && item.reason) {
      card.querySelector("[data-why]")!.innerHTML = paragraphs(`${t("blocked")}. ${whyNot(item.reason[lang])}`);
      card.classList.add("refused");
    }
    const up = dangers.includes(item) || best.includes(item);
    app.querySelector(up ? "#top" : `[data-group="${groupOf(item, free)}"]`)!.append(card);
  }
  const tied = best.some((x) => x.places[0] !== x.places[1]);
  // Why the house is not to be sealed or insulated, in sight without ticking anything.
  const refusal = SEALS.map((id) => list.find((x) => x.id === id && x.refused)?.reason?.[lang]).find(Boolean);
  app.querySelector("#ranking")!.innerHTML = paragraphs(
    noStove() ? (refusal ? `${t("blocked")}. ${whyNot(refusal)}` : whichStove()) : undecided ? t("answer") : [refusal ? `${t("blocked")}. ${refusal}` : "", tied ? t("tied") : ""].join("\n"),
  );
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
  $("#now").hidden = false;
  $("#money").hidden = false;
  svg.style.setProperty("--warm", String(Math.min(1, Math.max(0, (r.night.indoorC.mid - 6) / 14))));
  const heater = catalog.heaters.find((h) => h.id === inCatalog(forEngine(scenario, catalog.cities.find((c) => c.id === scenario.city)!.usualHeater).heater))!;
  app.querySelector("svg")!.classList.toggle("vented", heater.vented);

  $("#temps").innerHTML = `<span>${t("outside")} <b>${num(r.night.outdoorC, lang)} °C</b></span>
<span>${t("inside")} <b>${range(r.night.indoorC, lang)} °C</b></span>
${r.night.coldestC ? `<span>${t("coldest")} <b>${range(r.night.coldestC, lang)} °C</b></span>` : ""}
<span class="bill">${r.validated && r.monthlyClp ? `${t("billShort")} <b>${range(r.monthlyClp, lang, 0, 1000, "$")}</b>` : ""}</span>`;

  for (const why of app.querySelectorAll<HTMLElement>("[data-why]")) {
    const block = r.blocked.find((b) => b.measure === why.dataset.why);
    why.innerHTML = paragraphs(block ? `${t("blocked")}. ${whyNot(block.reason[lang])}` : "");
    why.closest("label")!.classList.toggle("refused", !!block);
  }
  for (const button of app.querySelectorAll<HTMLButtonElement>("button[data-add]")) {
    const add = r.blocked.find((b) => b.measure === button.dataset.add)?.add;
    button.hidden = !add;
    button.value = add ?? "";
  }
  // Nothing to take out if the person says there is none.
  for (const [measure, flame] of Object.entries(REMOVES)) {
    const box = app.querySelector<HTMLInputElement>(`input[value="${measure}"]`)!;
    box.closest("label")!.hidden = scenario.flames[flame] === "no";
  }
  offer(scenario);
  // The two questions only matter with a gas cooker; what is already there is not offered again.
  const gas = scenario.flames.gasCooker !== "no";
  $("#gas").hidden = !gas;
  for (const [measure, present] of [["ventilation", "vents"], ["co-alarm", "coAlarm"]] as const) {
    app.querySelector(`input[value="${measure}"]`)!.closest("label")!.hidden = gas && scenario.flames[present] === "yes";
  }
  // Warnings for the house as it is stay up: ticking a new heater has not installed it.
  const warnings = [...new Map([...base.warnings, ...r.warnings].map((w) => [w.code, w])).values()].sort((a, b) => urgency(a.code) - urgency(b.code));
  const say = (w: Result["warnings"][number]) => `<p class="${w.severity}">${esc(w.text[lang])} <a href="${esc(w.url)}" rel="noreferrer">${linkName(w.code)}</a></p>`;
  // What is already up top, from the answers themselves, is not said twice.
  const up = lifeCodes(scenario.flames, scenario.heater, scenario.woodStove, scenario.rest);
  const above = saidAlready(up, scenario.heater, scenario.rest);
  const [worst, ...others] = warnings.filter((w) => !above.includes(w.code));
  const open = app.querySelector<HTMLDetailsElement>("#air details")?.open;
  const air = warnings.length
    ? `<h2>${t("airTitle")}</h2><p class="sos">${t("emergency")}</p>${worst ? say(worst) : ""}${others.length ? `<details${open ? " open" : ""}><summary>${t("moreWarnings")} (${others.length})</summary>${others.map(say).join("")}</details>` : ""}`
    : "";
  // What costs nothing and can be done tonight, in the official words, ahead of anything to buy.
  const tonight = base.steps;
  $("#now").innerHTML = tonight.length
    ? `<div class="now"><h3>${t("today")}</h3>${tonight.map((s) => `<p>${esc(s.text[lang])} <a href="${esc(s.url)}" rel="noreferrer">${t("guide")}</a></p>`).join("")}</div>`
    : "";
  // Rewriting the same text would make a screen reader read it all again on every tap.
  const box = $("#air");
  const said = [lang, ...up, "|", ...warnings.map((w) => w.code)].join();
  if (box.dataset.said !== said) {
    box.dataset.said = said;
    box.innerHTML = air;
  }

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
  const { lo, mid, hi } = r.warmerC;
  // A plan can leave the house colder (more air coming in): call it that.
  const degrees = !applied.length
    ? ""
    : mid <= -0.05
      ? `<dt>${t("colder")}</dt><dd>${range({ lo: -hi, mid: -mid, hi: -lo }, lang, 1)} °C</dd>`
      : `<dt>${t("warmer")}</dt><dd>${warmer}</dd>`;
  const short = { yes: "", sometimes: "notAlways", no: "cannot" } as const;
  const reach = short[r.comfort.reaches];
  const pesos = money
    ? `<dt>${t("bill")}</dt><dd>${range(money, lang, 0, 1000, "$")}<small>${t("schedule")}${r.calibrated ? ` ${t("calibrated")}` : ""}</small></dd>${saved}`
    : "";
  // What limits the figures is said above the first of them.
  const notes = [
    money ? "" : t(r.validated ? "noPrice" : "noMoney"),
    money && r.priceAssumed ? t("priceAssumed") : "",
    r.billsUnexplained ? t("unexplained") : "",
    scenario.city === "santiago" ? t("santiago") : "",
    scenario.heater === UNKNOWN ? t("unknownFigures") : "",
    !scenario.heater || (scenario.heater === NONE && (!scenario.rest || scenario.rest === UNKNOWN)) ? t("assumed").replace("{h}", heater.name[lang].toLowerCase()) : "",
    unanswered(scenario.flames, scenario.heater, scenario.rest) ? t("unsealed") : "",
    reach ? t(reach).replace("{t}", num(r.comfort.setpointC, lang)) : "",
  ];
  $("#notes").innerHTML = notes.filter(Boolean).map((n) => `<p>${n}</p>`).join("");
  $("#money").innerHTML = `<dl>${r.lead === "warmth" ? degrees + pesos : pesos + degrees}
<dt>${t("energy")}</dt><dd>${range(r.monthlyKwh, lang, 0, 10)} kWh</dd>
<dt>${t("humidity")}</dt><dd>${t(r.humidity.mouldRisk)} <small>${t("rh")}: ${range(r.humidity.indoorRh, lang)} %</small></dd></dl>`;

  $("#table").innerHTML = ELEMENTS.map((e) => `<tr><th scope="row">${t(e)}</th><td>${range(atLeastZero(r.lossW[e]), lang, 0, 10)} W</td></tr>`).join("");
  const names = (id: string) => esc(catalog.measures.find((m) => m.id === id)!.name[lang]);
  $<HTMLButtonElement>("#print").disabled = !applied.length;
  $("#sheet").innerHTML = `<h2>abrigo — ${t("sheet")}</h2>
<p>${esc(catalog.cities.find((c) => c.id === scenario.city)!.name)} · ${esc(catalog.houses.find((h) => h.id === scenario.house)!.name[lang])} · ${new Date().toLocaleDateString(lang === "es" ? "es-CL" : "en-GB")}</p>
<ol>${applied.map((id) => `<li>${[names(id), r.costs[id] ? range(r.costs[id], lang, 0, 1000, "$") : "", REPLACES.includes(id) ? `<b>${t("retireOld")}</b>` : "", checkFlueBefore(id, r.warnings) ? `<b>${t("checkFlueBefore")}</b>` : ""].filter(Boolean).join(": ")}</li>`).join("")}</ol>
${[...base.warnings, ...r.warnings].filter((w, i, all) => w.severity === "danger" && all.findIndex((o) => o.code === w.code) === i).map((w) => `<p><b>${esc(w.text[lang])}</b></p>`).join("")}
${scenario.heater === UNKNOWN ? `<p><b>${t("unknownHeater")} ${t("unknownFigures")}</b></p>` : ""}
${scenario.flames.gasCooker !== "no" ? `<p><b>${t("neverSeal")}</b></p>` : ""}
<p>${t("ill")}</p>
<p>${t("quote")}</p>`;

  $("#sources").innerHTML = r.sources
    .map((s) => `<li><a href="${esc(s.url)}" rel="noreferrer">${esc((lang === "es" && SOURCES_ES[s.name]) || s.name)}</a>, ${esc(s.date)}${s.assumed ? ` (${t("estimated")})` : ""}</li>`)
    .join("");
  $("#when").textContent = t("approx").replace("{time}", new Date().toLocaleTimeString(lang === "es" ? "es-CL" : "en-GB", { hour: "2-digit", minute: "2-digit", hourCycle: "h23" }));
}

// With storage blocked the page works the same, only without the offline copy.
if (import.meta.env.PROD) {
  try {
    void navigator.serviceWorker?.register("./sw.js").catch(() => {});
  } catch {
    // Reading `navigator.serviceWorker` itself can be refused.
  }
}
void load();
