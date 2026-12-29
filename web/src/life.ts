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
export const OWN_SLEEP = ["co-indoors", "co-second-stove"];

export const LIFE: Record<string, { url: string; text: Text }> = {
  "co-indoors": {
    url: AIR,
    text: {
      es: "Tu estufa bota los gases dentro de la casa. No duermas con ella encendida y deja una ventana un poco abierta. Ante dolor de cabeza, mareo o náuseas: sal al aire libre y llama al 131.",
      en: "Your heater vents its gases into the house. Do not sleep with it on and keep a window slightly open. If you get a headache, dizziness or nausea: get outside and call 131.",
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
  "co-water-heater": {
    url: AIR,
    text: {
      es: "Si tienes un calefón dentro de la casa, pide que un instalador autorizado lo revise y lo saque afuera. Nunca en baño ni dormitorio.",
      en: "If you have a gas water heater indoors, have a licensed installer check it and move it outside. Never in a bathroom or bedroom.",
    },
  },
};

/** «I do not know which heater I have»: it counts as fire that stays in the room. */
export const UNKNOWN = "unknown";

/** «None of those»: not paraffin, unflued gas or a brazier. It does not say what does heat the home. */
export const NONE = "no";

/** The answers to «then what?» that name a heater. «Electricity or nothing» is chosen, never deduced. */
const NAMED = RESTS.filter((r) => r !== UNKNOWN) as string[];

/** What may be heating the home: "" is unanswered. */
const heating = (heater: string, rest: string): string => (heater === NONE ? rest : heater);

/** Ticked boxes that would make the engine take a fire as solved. */
const SOLVES = ["remove-brazier", "remove-second-stove", "water-heater-outside", "ventilation", "co-alarm"];

/** What was answered about the things the free advice speaks of. */
export interface Said { heater: string; otherStove?: FlameAnswer | undefined; waterHeater?: FlameAnswer | undefined }

/**
 * What the engine is told. No guess may leave anyone less protected than «I do not know»: while a
 * question about fire is unanswered nothing gets sealed or insulated (no vent or alarm is taken as
 * confirmed, no ticked box solves anything), and a heater nobody has named is a flued one nobody
 * has checked. `usual` is the city's most common heater, which the figures assume meanwhile.
 */
export function forEngine<T extends { heater: string; rest: string; woodStove?: string; flames: Record<string, FlameAnswer>; measures: string[] }>(scenario: T, usual: string): T & { said: Said } {
  const missing = unanswered(scenario.flames as Parameters<typeof unanswered>[0], scenario.heater, scenario.rest);
  const flames = Object.fromEntries(Object.entries(scenario.flames).map(([k, v]) => [k, v || "unknown"])) as Record<string, FlameAnswer>;
  if (missing) flames["vents"] = flames["coAlarm"] = "unknown";
  // Anything that is not one of the stoves is «I do not know», which the engine takes as the worst.
  let woodStove = (STOVES as readonly string[]).includes(scenario.woodStove ?? "") ? scenario.woodStove : null;
  let heater = scenario.heater || usual;
  if (heater === UNKNOWN) heater = "kerosene";
  else if (heater === NONE) {
    if (NAMED.includes(scenario.rest)) heater = scenario.rest;
    else {
      heater = "wood";
      woodStove = null;
      flames["flueChecked"] = "unknown";
    }
  }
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
  // What was answered, for the advice: the guesses above are only for the figures and refusals.
  const said = { heater: scenario.heater, otherStove: scenario.flames["otherStove"], waterHeater: scenario.flames["waterHeater"] };
  return { ...scenario, heater, flames: flames as T["flames"], measures, woodStove, said };
}

/** Whether some question about fire indoors still has no answer. */
export const unanswered = (flames: Record<"brazier" | "otherStove" | "gasCooker" | "waterHeater", FlameAnswer>, heater: string, rest: string): boolean =>
  !heating(heater, rest) || [flames.brazier, flames.otherStove, flames.gasCooker, flames.waterHeater].some((a) => !a);

export const OPEN = ["salamander", "fireplace"];

/** A stove nobody has checked closes nothing: said as soon as it is answered. Not for heaters without a flue. */
export const flueBlocks = (flueChecked: FlameAnswer, heater: string): boolean =>
  (flueChecked === "no" || flueChecked === UNKNOWN) && heater !== "electric" && !UNVENTED.includes(heater);

/** What the marked answers call for, the gravest first. A question left unanswered says nothing; an unknown heater does. */
export function lifeCodes(flames: Record<"brazier" | "otherStove" | "waterHeater", FlameAnswer>, heater: string, stove = "", rest = ""): string[] {
  // An open wood stove lets its smoke into the room, if wood may be what heats it.
  // So does one drawn before «none of those, electricity»: the two answers do not agree.
  const open = OPEN.includes(stove) && (["", UNKNOWN, "wood"].includes(heating(heater, rest)) || (heater === NONE && rest === "electric"));
  return [
    (open || UNVENTED.includes(heater) || heater === UNKNOWN) && "co-indoors",
    (flames.brazier === "yes" || heater === "brazier") && "co-brazier",
    flames.waterHeater === "yes" && "co-water-heater",
    flames.otherStove === "yes" && "co-second-stove",
  ].filter((c): c is string => !!c);
}
