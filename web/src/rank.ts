// «What to fix first»: each measure tried on its own, with what safety requires, ordered by the engine by yield per peso.
import type { Range, Result } from "./contract";

export const CHEAP_CLP = 200_000;
export type Group = "free" | "cheap" | "works";

export interface Ranked {
  id: string;
  /** Companions the life rule asks for; they are part of the price and the effect. */
  needs: string[];
  group: Group;
  cost: Range | null;
  saving: Range | null;
  warmer: Range;
  /** Set by the order: it helps this house noticeably. */
  worth: boolean;
  /** Best and worst place the margins allow, inside the engine's group. */
  places: [number, number];
  /** Set when it cannot be done safely as things are. */
  refused: boolean;
}

/** `null` when the engine could not answer. */
export type Simulate = (measures: string[]) => Promise<Result | null>;

export async function evaluate(id: string, free: boolean, simulate: Simulate): Promise<Ranked | null> {
  const plan = [id];
  let result = await simulate(plan);
  for (;;) {
    if (!result) return null;
    const add = result.blocked.find((b) => b.measure === id)?.add;
    if (!add || plan.includes(add)) break;
    plan.push(add);
    result = await simulate(plan);
  }
  const prices = plan.map((m) => (free && m === id ? undefined : result.costs[m])).filter((c): c is Range => !!c);
  const sum = (key: keyof Range) => prices.reduce((total, p) => total + p[key], 0);
  const cost = prices.length ? { lo: sum("lo"), mid: sum("mid"), hi: sum("hi") } : null;
  const refused = result.blocked.some((b) => b.measure === id);
  const saving = result.savingClp;
  const warmer = result.warmerC;
  return {
    id,
    needs: plan.slice(1),
    group: free && !cost ? "free" : (cost?.mid ?? 0) <= CHEAP_CLP ? "cheap" : "works",
    cost,
    saving,
    warmer,
    worth: false,
    places: [1, 1],
    refused,
  };
}

export interface Placed {
  id: string;
  worth: boolean;
  places: [number, number];
}

/** Puts the appraisals in the order the engine's economics gave. */
export function arrange(list: Ranked[], order: Placed[]): Ranked[] {
  return order.map(({ id, worth, places }) => ({ ...list.find((x) => x.id === id)!, worth, places }));
}
