/**
 * The warnings a life can depend on. They are part of the page, not asked of the
 * engine: they go up the moment an answer is marked, even with no engine at all.
 * The words are the engine's (crates/thermal/src/safety.rs); test/life.test.ts
 * fails when the two differ.
 */
import { type FlameAnswer, RESTS, STOVES, type Text } from "./contract";
import { LEAVE, STAY_OUT, SYMPTOMS } from "./symptoms";

/** Heaters that let their gases out inside the room. */
export const UNVENTED = ["kerosene", "lpg", "brazier"];

const AIR = "https://energia.gob.cl/node/22743";

/** Warnings whose advice about sleeping is ours: the linked page does not say it. */
export const OWN_SLEEP = ["co-indoors", "co-open", "co-unknown", "co-second-stove"];

export const LIFE: Record<string, { url: string; text: Text }> = {
  "co-indoors": {
    url: AIR,
    text: {
      es: `Las estufas a parafina y a gas sin cañón botan los gases dentro de la casa. No duermas con una encendida. Si no hay alarma, síntomas ni sospecha de monóxido, deja una ventana un poco abierta mientras la uses. ${SYMPTOMS.es}`,
      en: `Paraffin heaters and unflued gas heaters vent their gases into the house. Do not sleep with one on. If there is no alarm, no symptoms and no suspicion of monoxide, keep a window slightly open while you use it. ${SYMPTOMS.en}`,
    },
  },
  "co-brazier": {
    url: "https://www.senapred.gob.cl/invierno/",
    text: {
      es: `${SYMPTOMS.es} Si hay un brasero encendido o con brasas adentro, salgan todos aunque nadie se sienta mal y llamen a Bomberos (132): no entres a sacarlo, ni vuelvas cuando se enfríe, hasta que Bomberos lo autorice. Si ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido. No lo uses más adentro. SENAPRED: «No uses braseros en lugares cerrados, los gases de la combustión podrían ser fatales».`,
      en: `${SYMPTOMS.en} If a brazier is lit or has embers indoors, everyone get out even if nobody feels ill and call the fire brigade (132): do not go in to move it, nor go back once it has cooled, until the fire brigade says you may. If already dead and cold, take it out only with no alarm, symptoms or suspicion of monoxide. Use it indoors no more. SENAPRED, Chile's disaster agency: do not use braziers in closed places, the combustion gases can be fatal.`,
    },
  },
  "co-second-stove": {
    url: AIR,
    text: {
      es: `${SYMPTOMS.es} Si no hay alarma, síntomas ni sospecha de monóxido y usas otra estufa a gas, parafina, leña o pellet adentro: no la dejes encendida al dormir y ventila mientras esté encendida.`,
      en: `${SYMPTOMS.en} If there is no alarm, no symptoms and no suspicion of monoxide and you use another gas, paraffin, wood or pellet stove indoors: never leave it on while asleep, and air the room while it is on.`,
    },
  },
  "gas-cooker": {
    url: AIR,
    text: {
      es: "No calefacciones con la cocina ni el horno. Al cocinar, ventila abriendo una ventana solo si no hay alarma, síntomas ni sospecha de monóxido. Si además hay una estufa, una chimenea, un calefón o cualquier otro fuego encendido, no uses la campana ni un extractor, porque pueden devolver sus gases a la casa. La cocina nunca se sella: no tapes sus rejillas ni sus rendijas.",
      en: "Never heat the house with the cooker or oven. When cooking, air it by opening a window only if there is no alarm, no symptoms and no suspicion of monoxide. If a stove, a fireplace, a water heater or any other fire is also lit, do not use the cooker hood or an extractor fan, because they can pull its gases back into the house. Never seal the kitchen: leave its vents and gaps open.",
    },
  },
  "co-water-heater": {
    url: AIR,
    text: {
      es: "Si tienes un calefón dentro de la casa, pide que un instalador autorizado lo revise y lo saque afuera, apagado y frío. Nunca en baño ni dormitorio.",
      en: "If you have a gas water heater indoors, have a licensed installer check it and move it outside, off and cold. Never in a bathroom or bedroom.",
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
    es: `Una salamandra, una estufa hechiza o una chimenea abierta puede devolver humo y monóxido a la pieza. No duermas con ella encendida. Si no has dicho qué estufa es, cuéntala como una de estas. ${SYMPTOMS.es}`,
    en: `A salamander, a home-made stove or an open fireplace can send smoke and carbon monoxide back into the room. Do not sleep with it on. If you have not said which stove yours is, count it as one of these. ${SYMPTOMS.en}`,
  },
};

/** «I do not know which heater I have» names no fuel: whoever answers it may burn anything. */
export const UNKNOWN_STOVE: { url: string; text: Text } = {
  url: AIR,
  text: {
    es: `Si no sabes qué estufa tienes, cuéntala como una que bota los gases adentro: no duermas con ella encendida. ${SYMPTOMS.es}`,
    en: `If you do not know which heater you have, count it as one that vents its gases indoors: do not sleep with it on. ${SYMPTOMS.en}`,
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
export const heating = (heater: string, rest: string): string => (heater === NONE ? rest : heater);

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

/**
 * «Yes, an installer checked it» speaks of the stove that was there. With another heater, or another
 * stove drawn, nobody has said so of the new one: it goes back to «I do not know», which closes nothing.
 */
export const flueAfter = (flueChecked: FlameAnswer, before: string, now: string): FlameAnswer =>
  flueChecked === "yes" && !!before && before !== now ? UNKNOWN : flueChecked;

/** Every warning the page can put up by itself, by code. */
export const WARNINGS: Record<string, { url: string; text: Text }> = { ...LIFE, "co-open": OPEN_STOVE, "co-unknown": UNKNOWN_STOVE };

/** The paragraph of the symptoms, which goes above the warnings that need it. */
export const FIRST_LINE = "symptoms";

/** The order for a brazier, short enough to be read whole on a phone with large letters. */
export const BRAZIER_OUT = "brazier-out";
export const LEAVE_BRAZIER: Text = {
  es: "Brasas o brasero tibio, alarma, malestar o sospecha de monóxido: salgan todos ya, sin sacar nada. Afuera, llamen al 131 y 132.",
  en: "Embers or a warm brazier, alarm, anyone ill or suspicion of monoxide: everyone out now, take nothing. Outside, call 131 and 132.",
};

/** The same order for a home with no brazier marked. */
export const ORDER_OUT = "order-out";
export const LEAVE_NOW: Text = {
  es: "Alarma, malestar o sospecha de monóxido: salgan todos ya. Afuera, llamen al 131.",
  en: "Alarm, anyone ill or suspicion of monoxide: everyone out now. Outside, call 131.",
};

/** For whoever cannot leave: right under either order, where the jump lands. */
export const TRAPPED = "trapped";
export const CANNOT_LEAVE: Text = {
  es: "¿No puedes salir? Llama ya al 132 desde donde estás. No vuelvan hasta que Bomberos lo autorice.",
  en: "Cannot get out? Call 132 now from where you are. Do not go back until the fire brigade says you may.",
};

/**
 * The warnings as the page puts them up. A short order to leave goes first, where every jump lands;
 * then what to do about symptoms, once, in a paragraph of its own.
 */
export function lifeLines(codes: string[], lang: keyof Text, warned = codes.length > 0): { code: string; text: string }[] {
  const lines = codes.map((code) => ({ code, text: WARNINGS[code]!.text[lang].replace(SYMPTOMS[lang], "").trim() }));
  if (!warned) return lines;
  const order = codes.includes("co-brazier") ? { code: BRAZIER_OUT, text: LEAVE_BRAZIER[lang] } : { code: ORDER_OUT, text: LEAVE_NOW[lang] };
  const symptoms = codes.some((code) => WARNINGS[code]!.text[lang].includes(SYMPTOMS[lang]));
  return [order, { code: TRAPPED, text: CANNOT_LEAVE[lang] }, ...(symptoms ? [LEAVE, STAY_OUT].map((part) => ({ code: FIRST_LINE, text: part[lang] })) : []), ...lines];
}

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

type Marked = { flames: Fires & { flueChecked: FlameAnswer }; heater: string; woodStove: string; rest: string };

/** Each question answered so that it warns of nothing. */
const CALM: Record<string, string> = { brazier: "no", otherStove: "no", waterHeater: "no", gasCooker: "no", heater: "electric", rest: "electric", woodStove: "double", flueChecked: "yes" };

/** Whether the answer to this question has a warning up that answering it calmly would not. */
export function brings(question: string, marked: Marked): boolean {
  const calm = CALM[question];
  if (calm === undefined) return false;
  const up = ({ flames, heater, woodStove, rest }: Marked) =>
    [...lifeCodes(flames, heater, woodStove, rest), ...(flueBlocks(flames.flueChecked, heater) ? ["flue-unchecked"] : [])];
  const other =
    question === "heater" || question === "rest" || question === "woodStove"
      ? { ...marked, [question]: calm }
      : { ...marked, flames: { ...marked.flames, [question]: calm } };
  const without = up(other);
  return up(marked).some((code) => !without.includes(code));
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
