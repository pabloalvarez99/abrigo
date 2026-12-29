// «What to fix first». The engine tries each measure and orders them; this file only says how to show them.
import type { Range } from "./contract";

export const CHEAP_CLP = 200_000;
export type Group = "free" | "cheap" | "works";

/** One measure tried on its own, with what safety requires. */
export interface Appraised {
  id: string;
  /** Decided by the engine, never guessed from what the measure yields. */
  kind: "safety" | "saving";
  /** A safety measure that guards against something this house has or may have. */
  needed: boolean;
  /** What the life rule obliges to do first; part of the price and the effect. */
  needs: string[];
  /** Cannot be done safely as things are. */
  refused: boolean;
  /** This home has no such part, so the card is not shown. */
  notHere: boolean;
  reason: { es: string; en: string } | null;
  /** For something free to do, only what safety adds. */
  cost: Range | null;
  /** For something free to do, what buying it new would cost. */
  ifBought: Range | null;
  /** Per month at the same comfort. */
  saving: Range | null;
  /** Spending the same money on heating. */
  warmer: Range;
}

export interface Placed {
  id: string;
  /** Safety that is needed, or a saving that helps this house noticeably. */
  worth: boolean;
  /** Best and worst place the margins allow, inside the engine's group. */
  places: [number, number];
}

export type Ranked = Appraised & Placed;

/** Puts the appraisals in the order the engine's economics gave. */
export function arrange(list: Appraised[], order: Placed[]): Ranked[] {
  return order.map((placed) => ({ ...list.find((x) => x.id === placed.id)!, ...placed }));
}

export const groupOf = (r: Appraised, free: boolean): Group => (free && !r.cost ? "free" : (r.cost?.mid ?? 0) <= CHEAP_CLP ? "cheap" : "works");

/** Even the best case makes the monthly bill go up. */
export const dearer = (r: Appraised): boolean => !!r.saving && r.saving.hi < 0;

/** What a card says when its measure does not pay off. Never dress a poor buy up as protection. */
export function excuse(r: Appraised): "safety" | "notNeeded" | "littleForCost" | "little" | "nothing" {
  if (r.kind === "safety") return r.needed ? "safety" : "notNeeded";
  if ((r.saving?.mid ?? 0) <= 0 && r.warmer.mid <= 0) return "nothing";
  return r.cost || r.ifBought ? "littleForCost" : "little";
}
