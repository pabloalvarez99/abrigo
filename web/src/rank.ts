// «What to fix first»: each measure tried on its own, with what safety requires, ranked by yield per peso.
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
  /** Saves money or warms the house noticeably. */
  worth: boolean;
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
    worth: !refused && ((saving?.mid ?? 0) >= 500 || warmer.mid >= 0.2),
    refused,
  };
}

/** Pesos saved per month per peso spent, then degrees per peso. Free measures divide by one peso. */
export function rank(list: Ranked[]): Ranked[] {
  const per = (value: number, r: Ranked) => Math.max(0, value) / Math.max(1, r.cost?.mid ?? 0);
  return [...list].sort(
    (a, b) =>
      Number(b.worth) - Number(a.worth) ||
      per(b.saving?.mid ?? 0, b) - per(a.saving?.mid ?? 0, a) ||
      per(b.warmer.mid, b) - per(a.warmer.mid, a) ||
      a.id.localeCompare(b.id),
  );
}
