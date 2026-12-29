/**
 * The warnings a life can depend on. They are part of the page, not asked of the
 * engine: they go up the moment an answer is marked, even with no engine at all.
 * The words are the engine's (crates/thermal/src/safety.rs); test/life.test.ts
 * fails when the two differ.
 */
import { type FlameAnswer, RESTS, STOVES, type Text } from "./contract";

/** Heaters that let their gases out inside the room. */
export const UNVENTED = ["kerosene", "lpg", "brazier"];

const AIR = "https://energia.gob.cl/node/22743";

/** Warnings whose advice about sleeping is ours: the linked page does not say it. */
export const OWN_SLEEP = ["co-indoors", "co-open", "co-unknown", "co-second-stove"];

export const LIFE: Record<string, { url: string; text: Text }> = {
  "co-indoors": {
    url: AIR,
    text: {
      es: "Las estufas a parafina y a gas sin cañón botan los gases dentro de la casa. No duermas con una encendida y deja una ventana un poco abierta. Ante dolor de cabeza, mareo o náuseas: sal al aire libre y llama al 131.",
      en: "Paraffin heaters and unflued gas heaters vent their gases into the house. Do not sleep with one on and keep a window slightly open. If you get a headache, dizziness or nausea: get outside and call 131.",
    },
  },
  "co-brazier": {
    url: "https://www.senapred.gob.cl/invierno/",
    text: {
      es: "Si usas brasero adentro: sácalo. SENAPRED: «No uses braseros en lugares cerrados, los gases de la combustión podrían ser fatales». Ante dolor de cabeza o mareo: sal y llama al 131.",
      en: "If you use a brazier indoors: take it out. SENAPRED, Chile's disaster agency: do not use braziers in closed places, the combustion gases can be fatal. Headache or dizziness: get out and call 131.",
    },
  },
  "co-second-stove": {
    url: AIR,
    text: {
      es: "Si usas otra estufa a gas o parafina adentro, no la dejes encendida al dormir y ventila. Lo mismo si la otra estufa es a leña.",
      en: "If you use another gas or paraffin stove indoors, never leave it on while asleep, and air the room. The same if the other stove burns wood.",
    },
  },
  "gas-cooker": {
    url: AIR,
    text: {
      es: "No calefacciones con la cocina ni el horno, y ventila al cocinar. La cocina nunca se sella: no tapes sus rejillas ni sus rendijas.",
      en: "Never heat the house with the cooker or oven, and air it when cooking. Never seal the kitchen: leave its vents and gaps open.",
    },
  },
  "co-water-heater": {
    url: AIR,
    text: {
      es: "Si tienes un calefón dentro de la casa, pide que un instalador autorizado lo revise y lo saque afuera. Nunca en baño ni dormitorio.",
      en: "If you have a gas water heater indoors, have a licensed installer check it and move it outside. Never in a bathroom or bedroom.",
    },
  },
};

/**
 * The same warning for a salamander or an open fireplace: the text above names paraffin and gas, and
 * whoever has one of these would read that it is not about theirs.
 */
export const OPEN_STOVE: { url: string; text: Text } = {
  url: "https://webarchive.library.unt.edu/web/20121007172004/http://www.epa.gov/iaq/homes/hip-backdrafting.html",
  text: {
    es: "Una salamandra, una estufa hechiza o una chimenea abierta puede devolver humo y monóxido a la pieza. Si no has dicho qué estufa es, cuéntala así: no duermas con ella encendida. Ante dolor de cabeza, mareo o náuseas: sal al aire libre y llama al 131.",
    en: "A salamander, a home-made stove or an open fireplace can send smoke and carbon monoxide back into the room. If you have not said which stove yours is, count it as one: do not sleep with it on. Headache, dizziness or nausea: get outside and call 131.",
  },
};

/** «I do not know which heater I have» names no fuel: whoever answers it may burn anything. */
export const UNKNOWN_STOVE: { url: string; text: Text } = {
  url: AIR,
  text: {
    es: "Si no sabes qué estufa tienes, cuéntala como una que bota los gases adentro: no duermas con ella encendida. Ante dolor de cabeza, mareo o náuseas: sal al aire libre y llama al 131.",
    en: "If you do not know which heater you have, count it as one that vents its gases indoors: do not sleep with it on. If you get a headache, dizziness or nausea: get outside and call 131.",
  },
};

/** «I do not know which heater I have»: it counts as fire that stays in the room. */
export const UNKNOWN = "unknown";

/** «None of those»: not paraffin, unflued gas or a brazier. It does not say what does heat the home. */
export const NONE = "no";

/** The answers to «then what?» that name a heater. «Electricity or nothing» is chosen, never deduced. */
const NAMED = RESTS.filter((r) => r !== UNKNOWN) as string[];

/** The catalog has no heater nobody knows: the engine works its figures as for paraffin. */
export const inCatalog = (heater: string): string => (heater === UNKNOWN ? "kerosene" : heater);

/**
 * «None of those», then «electricity or nothing», from someone who had answered about a flue: there
 * may be a stove, so its drawing is asked too, and until it is answered nothing gets closed.
 */
export const stoveAsked = (heater: string, rest: string, flueChecked: FlameAnswer): boolean => heater === NONE && rest === "electric" && !!flueChecked;
export const stoveMissing = (heater: string, rest: string, flueChecked: FlameAnswer, stove: string): boolean => stoveAsked(heater, rest, flueChecked) && !stove;

/** What may be heating the home: "" is unanswered. */
const heating = (heater: string, rest: string): string => (heater === NONE ? rest : heater);

/** Ticked boxes that would make the engine take a fire as solved. */
const SOLVES = ["remove-brazier", "remove-second-stove", "water-heater-outside", "ventilation", "co-alarm"];

/**
 * What the engine is told. No guess may leave anyone less protected than «I do not know»: while a
 * question about fire is unanswered nothing gets sealed or insulated (no vent or alarm is taken as
 * confirmed, no ticked box solves anything), and a heater nobody has named is a flued one nobody
 * has checked. `usual` is the city's most common heater, which the figures assume meanwhile.
 */
export function forEngine<T extends { heater: string; rest: string; woodStove?: string; flames: Record<string, FlameAnswer>; measures: string[] }>(scenario: T, usual: string): T {
  const noStove = stoveMissing(scenario.heater, scenario.rest, scenario.flames["flueChecked"] ?? "", scenario.woodStove ?? "");
  const missing = noStove || unanswered(scenario.flames as Parameters<typeof unanswered>[0], scenario.heater, scenario.rest);
  const flames = Object.fromEntries(Object.entries(scenario.flames).map(([k, v]) => [k, v || "unknown"])) as Record<string, FlameAnswer>;
  if (missing) flames["vents"] = flames["coAlarm"] = "unknown";
  // «I do not know which stove» is an answer and is sent as one: `null` tells the engine that nothing
  // was said, and it may then let the house be insulated.
  let woodStove = ([...STOVES, UNKNOWN] as string[]).includes(scenario.woodStove ?? "") ? scenario.woodStove : null;
  let heater = scenario.heater || usual;
  // «I do not know» goes to the engine as such: it takes it as the worst and says so.
  if (heater === NONE) {
    if (NAMED.includes(scenario.rest)) heater = scenario.rest;
    else {
      heater = "wood";
      woodStove = UNKNOWN;
      flames["flueChecked"] = "unknown";
    }
  }
  if (noStove) woodStove = UNKNOWN;
  const measures = missing ? scenario.measures.filter((m) => !SOLVES.includes(m)) : scenario.measures;
  // With the heating unanswered, nothing said about a stove or a flue speaks for the home.
  if (!scenario.heater) {
    flames["flueChecked"] = "unknown";
    woodStove = null;
  }
  // Someone who names an electric heater is not asked about stoves or flues: what was answered for
  // another heater is not sent. «None of those» then «electricity or nothing» keeps a stove already
  // drawn and a flue already answered, and the engine then closes nothing.
  if (scenario.heater === "electric") {
    delete flames["flueChecked"];
    woodStove = null;
  } else if (scenario.heater === NONE && scenario.rest === "electric" && !scenario.flames["flueChecked"]) delete flames["flueChecked"];
  return { ...scenario, heater, flames: flames as T["flames"], measures, woodStove };
}

/** Whether some question about fire indoors still has no answer. */
export const unanswered = (flames: Record<"brazier" | "otherStove" | "gasCooker" | "waterHeater", FlameAnswer>, heater: string, rest: string): boolean =>
  !heating(heater, rest) || [flames.brazier, flames.otherStove, flames.gasCooker, flames.waterHeater].some((a) => !a);

export const OPEN = ["salamander", "fireplace"];

/** A stove nobody has checked closes nothing: said as soon as it is answered. Not for heaters without a flue. */
export const flueBlocks = (flueChecked: FlameAnswer, heater: string): boolean =>
  (flueChecked === "no" || flueChecked === UNKNOWN) && heater !== "electric" && !UNVENTED.includes(heater);

/** Every warning the page can put up by itself, by code. */
export const WARNINGS: Record<string, { url: string; text: Text }> = { ...LIFE, "co-open": OPEN_STOVE, "co-unknown": UNKNOWN_STOVE };

type Fires = Record<"brazier" | "otherStove" | "waterHeater", FlameAnswer> & { gasCooker?: FlameAnswer };

/**
 * What the marked answers call for, the gravest first. A question left unanswered says nothing;
 * «I do not know» counts as yes. A brazier that heats the home is told to leave it, not how to use it.
 */
export function lifeCodes(flames: Fires, heater: string, stove = "", rest = ""): string[] {
  const h = heating(heater, rest);
  const there = (a: FlameAnswer | undefined) => a === "yes" || a === UNKNOWN;
  // An open wood stove lets its smoke into the room, if wood may be what heats it; a wood stove
  // nobody has picked counts as one. So does one drawn before «none of those, electricity»: the two
  // answers do not agree.
  const open =
    (OPEN.includes(stove) && (["", UNKNOWN, "wood"].includes(h) || (heater === NONE && rest === "electric"))) ||
    (h === "wood" && (!stove || stove === UNKNOWN)) ||
    (stove === UNKNOWN && heater === NONE && rest === "electric");
  return [
    (h === "kerosene" || h === "lpg") && "co-indoors",
    h === UNKNOWN && "co-unknown",
    open && "co-open",
    (there(flames.brazier) || h === "brazier") && "co-brazier",
    there(flames.waterHeater) && "co-water-heater",
    there(flames.otherStove) && "co-second-stove",
    there(flames.gasCooker) && "gas-cooker",
  ].filter((c): c is string => !!c);
}

/**
 * Of the engine's own warnings, those the lines above already say for this home. Its `co-indoors`
 * is the open stove's or the unknown heater's there, and beside a brazier that heats the home it
 * would say how to use what has just been told to leave.
 */
export function saidAlready(codes: string[], heater: string, rest: string): string[] {
  const indoors = codes.includes("co-open") || codes.includes("co-unknown") || heating(heater, rest) === "brazier";
  return indoors ? [...codes, "co-indoors"] : codes;
}
