// Property 9: the written figure holds the real one, whatever the numbers.
import * as fc from "fast-check";
import { describe, it, expect } from "vitest";
import type { Lang, Range } from "../src/contract";
import { num, range } from "../src/format";

const times = Number(process.env.PROPERTIES_TIMES ?? 1);
const read = (text: string, lang: Lang) =>
  (text.match(/-?\$?[\d.,]*\d/g) ?? []).map((n) =>
    Number(lang === "es" ? n.replace(/[$.]/g, "").replace(",", ".") : n.replace(/[$,]/g, "")),
  );

// Hundredths: figures of pesos, degrees and kWh, not denormals.
const figure = fc.integer({ min: -500_000_000, max: 500_000_000 }).map((n) => n / 100);
const ranges = fc.tuple(figure, figure, figure).map((v): Range => {
  const [lo, mid, hi] = [...v].sort((a, b) => a - b) as [number, number, number];
  return { lo, mid, hi };
});

describe("written figures", () => {
  it("never look narrower than the money they stand for, nor lose the centre", async () => {
    await fc.assert(
      fc.property(ranges, fc.constantFrom<Lang>("es", "en"), fc.constantFrom(10, 1000), (r, lang, step) => {
        const shown = read(range(r, lang, 0, step), lang);
        const [lo, hi] = [shown[0]!, shown.at(-1)!];
        expect(lo).toBeLessThanOrEqual(r.lo);
        expect(hi).toBeGreaterThanOrEqual(r.hi);
        expect(lo).toBeLessThanOrEqual(r.mid);
        expect(hi).toBeGreaterThanOrEqual(r.mid);
      }),
      { numRuns: 300 * times },
    );
  });

  it("round to the digits asked, in order, with no «NaN» or «-0»", async () => {
    await fc.assert(
      fc.property(ranges, fc.constantFrom<Lang>("es", "en"), fc.constantFrom(0, 1), (r, lang, digits) => {
        const text = range(r, lang, digits);
        expect(text).not.toMatch(/NaN|∞|-0(?![.,]?\d)/);
        const shown = read(text, lang);
        const half = 0.5 / 10 ** digits + 1e-6;
        expect(Math.abs(shown[0]! - r.lo)).toBeLessThanOrEqual(half);
        expect(Math.abs(shown.at(-1)! - r.hi)).toBeLessThanOrEqual(half);
        expect(num(-0.001, lang)).toBe("0");
      }),
      { numRuns: 300 * times },
    );
  });
});
