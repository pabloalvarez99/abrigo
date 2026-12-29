// Mirrors CONTRATO.md, "Web <-> engine".
export type Lang = "es" | "en";
export type Text = Record<Lang, string>;
export interface Range { lo: number; mid: number; hi: number }
export const ELEMENTS = ["roof", "walls", "windows", "floor", "air"] as const;
export type Element = (typeof ELEMENTS)[number];

export interface Source { name: string; url: string; date: string; assumed: boolean }

export interface Catalog {
  cities: { id: string; name: string; usualHeater: string }[];
  houses: { id: string; name: Text; note: Text }[];
  heaters: { id: string; name: Text; combustion: boolean; vented: boolean }[];
  measures: { id: string; name: Text; free: boolean }[];
  sources: Source[];
}

/** The fires besides the main heater. "unknown" counts as "there is one", and so does "": not answered yet. */
export const FLAMES = ["brazier", "otherStove", "gasCooker", "waterHeater"] as const;
export type Flame = (typeof FLAMES)[number];
/** Asked only of homes with a gas cooker: what is already installed. */
export const PRESENT = ["vents", "coAlarm"] as const;
export type Present = (typeof PRESENT)[number];
export const ANSWERS = ["", "unknown", "no", "yes"] as const;
export type FlameAnswer = (typeof ANSWERS)[number];
/** The wood stoves of crates/catalog, in the order they are drawn. */
export const STOVES = ["certified", "double", "single", "cooker", "salamander", "fireplace"] as const;
/** Asked of whoever heats with none of paraffin, unflued gas or a brazier. */
export const RESTS = ["wood", "pellet", "lpg-flued", "electric", "unknown"] as const;
export interface Scenario { city: string; house: string; heater: string; rest: string; woodStove: string; flames: Record<Flame | Present | "flueChecked", FlameAnswer>; measures: string[]; bills: Bill[]; heats: Heats }
export const HEATS = ["part", "all"] as const;
export type Heats = (typeof HEATS)[number];
export interface Bill { month: number; clp: number }

export interface Result {
  night: { outdoorC: number; coldestC: Range | null; indoorC: Range };
  lossW: Record<Element, Range>;
  lead: "warmth" | "money";
  comfort: { setpointC: number; reaches: "yes" | "sometimes" | "no" };
  monthlyKwh: Range;
  monthlyClp: Range | null;
  savingClp: Range | null;
  warmerC: Range;
  humidity: { mouldRisk: "low" | "medium" | "high"; indoorRh: Range };
  applied: string[];
  warnings: { code: string; severity: "info" | "danger"; text: Text; url: string }[];
  blocked: { measure: string; reason: Text; add: string | null }[];
  costs: Record<string, Range>;
  sources: Source[];
  validated: boolean;
  calibrated: boolean;
  billsUnexplained: boolean;
  steps: { id: string; url: string; text: { es: string; en: string } }[];
  priceAssumed: boolean;
}

export type Request =
  | { v: 1; op: "catalog" }
  | { v: 1; op: "climate"; city: string; csv: string }
  | ({ v: 1; op: "simulate" } & Scenario)
  | ({ v: 1; op: "appraise"; measure: string } & Scenario)
  | { v: 1; op: "order"; lead: "warmth" | "money"; items: import("./rank").Appraised[] };
export type Answer<T> = ({ ok: true } & T) | { ok: false; error: string };
