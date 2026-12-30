// The line of the builder's sheet beside a job that brings another heater.
import { expect, it } from "vitest";
import { STRINGS } from "../src/i18n";

it("orders nothing removed, moved or disconnected: the jobs that do carry their own conditions", () => {
  for (const lang of ["es", "en"] as const) {
    expect(STRINGS[lang].retireOld).toMatch(/no se usa más|is not used again/);
    expect(STRINGS[lang].retireOld).not.toMatch(/sale|sac[aá]|s[aá]que|retir|muev|desconect|leaves|take|remove|move|disconnect/i);
  }
});
