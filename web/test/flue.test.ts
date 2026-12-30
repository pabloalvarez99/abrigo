import { readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { STRINGS } from "../src/i18n";
import { flueAfter, UNKNOWN } from "../src/life";
import { REPLACES } from "../src/sheet";

const catalog = readFileSync(new URL("../../crates/thermal/src/safety.rs", import.meta.url), "utf8");
const page = readFileSync(new URL("../src/main.ts", import.meta.url), "utf8");

test("an installer's yes does not pass to another heater or another stove", () => {
  for (const [before, now] of [["wood", "pellet"], ["pellet", "lpg-flued"], ["wood", "electric"], ["double", "salamander"], ["certified", UNKNOWN]] as const)
    expect(flueAfter("yes", before, now), `${before} to ${now}`).toBe(UNKNOWN);
  // Nothing was named before, or nothing changed: the answer still speaks of the same stove.
  expect(flueAfter("yes", "", "wood")).toBe("yes");
  expect(flueAfter("yes", "wood", "wood")).toBe("yes");
  for (const said of ["", "no", UNKNOWN] as const) expect(flueAfter(said, "wood", "pellet")).toBe(said);
});

test("both forms forget the installer's visit when the heater or the drawing changes", () => {
  expect(page.match(/^ +forgetFlue\(/gm)).toHaveLength(4);
});

test("the paper says the old heater leaves before the house is closed", () => {
  expect(STRINGS.es.retireOld).toMatch(/sale de la casa y no se usa más.*no selles ni aísles/);
  expect(STRINGS.en.retireOld).toMatch(/leaves the house and is not used again.*do not seal or insulate/);
  expect(page).toContain("REPLACES.includes(id)");
  for (const id of REPLACES) expect(catalog).toContain(`"${id}"`);
  // A heat pump beside the old heater solves nothing: the job is to replace it.
  expect(catalog).toMatch(/Cambiar la estufa por aire acondicionado/);
});

test("the stove and its flue are checked by an installer, and that alone is not enough", () => {
  expect(STRINGS.es.flueNotEnough).toMatch(/hasta que un instalador revise la estufa y el cañón.*no basta/);
  expect(STRINGS.en.flueNotEnough).toMatch(/until an installer has checked the stove and its flue.*not enough/);
});
