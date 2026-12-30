/** What the printed sheet says beside a job: the builder reads the paper, not the page. */
export const SEALS = ["ceiling-insulation", "draughtproofing"];

/** Every job the engine holds to close the house (`may_seal` in crates/thermal/src/safety.rs). */
const CLOSES = [...SEALS, "wall-insulation", "floor-insulation", "double-glazing"];

/** Whether an installer has to see the stove and its flue before this job: it closes the house, and a flue stays or arrives. */
export const checkFlueBefore = (measure: string, warnings: { code: string }[]): boolean => CLOSES.includes(measure) && warnings.some((w) => w.code === "flued-fire");
