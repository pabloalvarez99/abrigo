import type { FlameAnswer, Lang } from "./contract";
import { STRINGS } from "./i18n";
import { heating, NONE, UNKNOWN } from "./life";

/** What the printed sheet says beside a job: the builder reads the paper, not the page. */
export const SEALS = ["ceiling-insulation", "draughtproofing"];

/** Every job the engine holds to close the house (`may_seal` in crates/thermal/src/safety.rs). */
const CLOSES = [...SEALS, "wall-insulation", "floor-insulation", "double-glazing"];

/** Whether an installer has to see the stove and its flue before this job: it closes the house, and a flue stays or arrives. */
export const checkFlueBefore = (measure: string, warnings: { code: string }[]): boolean => CLOSES.includes(measure) && warnings.some((w) => w.code === "flued-fire");

/** The jobs that put another heater in: the old one kept as a spare burns inside the house just closed. */
export const REPLACES = ["electric-heater", "heat-pump", "flued-heater"];

/**
 * What the sheet says of the heater that was there. A brazier, or what may be one, leaves only in the
 * words of its own job, which rule out embers, the alarm, symptoms and suspicion.
 */
export function retireLine(lang: Lang, heater: string, rest: string, flames: { brazier: FlameAnswer; otherStove: FlameAnswer }, brazierJob: string): string {
  const h = heating(heater, rest);
  const unnamed = ["", NONE, UNKNOWN].includes(h);
  return h === "brazier" || (unnamed && flames.brazier !== "no") ? `${brazierJob}. ${STRINGS[lang].retireBrazier}` : STRINGS[lang].retireOld;
}
