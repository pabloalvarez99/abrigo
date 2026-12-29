// Mirrors CONTRATO.md, "Web <-> engine".
export type Lang = "es" | "en";
export type Text = Record<Lang, string>;
export interface Range { lo: number; mid: number; hi: number }
export const ELEMENTS = ["roof", "walls", "windows", "floor", "air"] as const;
export type Element = (typeof ELEMENTS)[number];

export interface Catalog {
  cities: { id: string; name: string; note: Text }[];
  houses: { id: string; name: Text; note: Text; roofInsulationMm: number }[];
  heaters: { id: string; name: Text; combustion: boolean; vented: boolean }[];
  measures: { id: string; name: Text; free: boolean }[];
  sources: { name: string; url: string; date: string; assumed: boolean }[];
}

export interface Scenario { city: string; house: string; heater: string; measures: string[] }

export interface Result {
  night: { outdoorC: number; indoorC: Range };
  lossW: Record<Element, Range>;
  monthlyClp: Range | null;
  savingClp: Range | null;
  warmerC: Range;
  monthlyKwh: Range;
  applied: string[];
  humidity: { mouldRisk: "low" | "medium" | "high"; indoorRh: Range };
  warnings: { code: string; severity: "info" | "danger"; text: Text }[];
  blocked: { measure: string; reason: Text }[];
  validated: boolean;
}

export type Request =
  | { v: 1; op: "catalog" }
  | { v: 1; op: "climate"; city: string; csv: string }
  | ({ v: 1; op: "simulate" } & Scenario);
export type Answer<T> = ({ ok: true } & T) | { ok: false; error: string };
