import type { Lang, Range } from "./contract";

const locale: Record<Lang, string> = { es: "es-CL", en: "en-GB" };

export function num(value: number, lang: Lang, digits = 0): string {
  // Adding 0 turns -0 into 0.
  const factor = 10 ** digits;
  return new Intl.NumberFormat(locale[lang], { maximumFractionDigits: digits }).format(Math.round(value * factor) / factor + 0);
}

/** "entre 12 y 15", or a single figure when both ends round to the same text. */
export function range(r: Range, lang: Lang, digits = 0, step = 0, unit = ""): string {
  // Money is rounded outwards to `step` so the page never looks more exact than the engine.
  const lo = unit + num(step ? Math.floor(r.lo / step) * step : r.lo, lang, digits);
  const hi = unit + num(step ? Math.ceil(r.hi / step) * step : r.hi, lang, digits);
  if (lo === hi) return lo;
  return lang === "es" ? `entre ${lo} y ${hi}` : `${lo} to ${hi}`;
}
