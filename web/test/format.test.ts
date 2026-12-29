import { describe, expect, it } from "vitest";
import { range } from "../src/format";
import { STRINGS } from "../src/i18n";
import { strength } from "../src/section";

describe("figures", () => {
  it("shows the margin, rounded outwards", () => {
    expect(range({ lo: 48_900, mid: 55_000, hi: 61_100 }, "es", 0, 1000)).toBe("entre 48.000 y 62.000");
    expect(range({ lo: 48_900, mid: 55_000, hi: 61_100 }, "es", 0, 1000, "$")).toBe("entre $48.000 y $62.000");
    expect(range({ lo: 11.6, mid: 12, hi: 12.4 }, "en")).toBe("12");
    expect(range({ lo: -0.2, mid: 0, hi: 0.2 }, "es")).toBe("0");
  });

  it("never glows without a leak", () => {
    expect(strength(0, 900)).toBe(0);
    expect(strength(450, 900)).toBe(0.5);
    expect(strength(2000, 900)).toBe(1);
    expect(strength(100, 0)).toBe(0);
  });

  it("speaks both languages completely", () => {
    expect(Object.keys(STRINGS.en).sort()).toEqual(Object.keys(STRINGS.es).sort());
  });
});
