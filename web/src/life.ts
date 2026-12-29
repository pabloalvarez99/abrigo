/**
 * The warnings a life can depend on. They are part of the page, not asked of the
 * engine: they go up the moment an answer is marked, even with no engine at all.
 * The words are the engine's (crates/thermal/src/safety.rs); test/life.test.ts
 * fails when the two differ.
 */
import { type FlameAnswer, STOVES, type Text } from "./contract";

/** Heaters that let their gases out inside the room. */
export const UNVENTED = ["kerosene", "lpg", "brazier"];

const AIR = "https://energia.gob.cl/node/22743";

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

/** «None of those»: not paraffin, unflued gas or a brazier. */
export const NONE = "no";

/** Ticked boxes that would make the engine take a fire as solved. */
const SOLVES = ["remove-brazier", "remove-second-stove", "water-heater-outside", "ventilation", "co-alarm"];

/**
 * What the engine is told. While a question about fire is unanswered, nothing gets sealed or
 * insulated: no vent or alarm is taken as confirmed, and no ticked box solves anything. `usual`
 * is the city's most common heater, which the figures assume while the person has not named one.
 */
export function forEngine<T extends { heater: string; woodStove?: string; flames: Record<string, FlameAnswer>; measures: string[] }>(scenario: T, usual: string): T {
  const missing = unanswered(scenario.flames as Parameters<typeof unanswered>[0], scenario.heater);
  const flames = Object.fromEntries(Object.entries(scenario.flames).map(([k, v]) => [k, v || "unknown"])) as Record<string, FlameAnswer>;
  if (missing) flames["vents"] = flames["coAlarm"] = "unknown";
  let heater = scenario.heater || usual;
  if (heater === UNKNOWN) heater = "kerosene";
  else if (heater === NONE) heater = UNVENTED.includes(usual) ? "electric" : usual;
  const measures = missing ? scenario.measures.filter((m) => !SOLVES.includes(m)) : scenario.measures;
  // Anything that is not one of the stoves is «I do not know», which the engine takes as the worst.
  const woodStove = (STOVES as readonly string[]).includes(scenario.woodStove ?? "") ? scenario.woodStove : null;
  // Someone who names an electric heater is not asked about stoves or flues: what was answered
  // for another heater is not sent. Electric deduced from «none of those» keeps both, and the
  // engine then closes nothing.
  if (scenario.heater === "electric") {
    delete flames["flueChecked"];
    return { ...scenario, heater, flames: flames as T["flames"], measures, woodStove: null };
  }
  return { ...scenario, heater, flames: flames as T["flames"], measures, woodStove };
}

/** Whether some question about fire indoors still has no answer. */
export const unanswered = (flames: Record<"brazier" | "otherStove" | "gasCooker" | "waterHeater", FlameAnswer>, heater: string): boolean =>
  !heater || [flames.brazier, flames.otherStove, flames.gasCooker, flames.waterHeater].some((a) => !a);

export const OPEN = ["salamander", "fireplace"];

/** What the marked answers call for, the gravest first. A question left unanswered says nothing; an unknown heater does. */
export function lifeCodes(flames: Record<"brazier" | "otherStove" | "waterHeater", FlameAnswer>, heater: string, stove = ""): string[] {
  // An open wood stove lets its smoke into the room, if wood may be what heats it.
  const open = OPEN.includes(stove) && ["", NONE, "wood"].includes(heater);
  return [
    (open || UNVENTED.includes(heater) || heater === UNKNOWN) && "co-indoors",
    (flames.brazier === "yes" || heater === "brazier") && "co-brazier",
    flames.waterHeater === "yes" && "co-water-heater",
    flames.otherStove === "yes" && "co-second-stove",
  ].filter((c): c is string => !!c);
}
