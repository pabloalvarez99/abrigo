// Dev-server fixture to design the screen before the engine exists. Every figure is invented.
import type { Ask } from "./client";
import type { Catalog, Range, Result } from "./contract";

const around = (mid: number): Range => ({ lo: mid * 0.8, mid, hi: mid * 1.2 });
const both = (es: string, en: string) => ({ es, en });

const catalog: Catalog = {
  cities: [{ id: "concepcion", name: "Concepción", note: both("", "") }],
  houses: [{ id: "a", name: both("Casa de madera, un piso", "Timber house, one storey"), note: both("", ""), roofInsulationMm: 0 }],
  heaters: [
    { id: "kerosene", name: both("Estufa a parafina", "Kerosene heater"), combustion: true, vented: false },
    { id: "electric", name: both("Estufa eléctrica", "Electric heater"), combustion: false, vented: false },
  ],
  measures: [
    { id: "night-curtains", name: both("Cerrar cortinas de noche", "Close curtains at night"), free: true },
    { id: "draughtproofing", name: both("Sellar rendijas", "Seal draughts"), free: false },
    { id: "ceiling-insulation", name: both("Aislar el techo", "Insulate the roof"), free: false },
  ],
  sources: [{ name: "Maqueta", url: "#", date: "2026-12-28", assumed: true }],
};

export const mockAsk: Ask = async <T>(request: Parameters<Ask>[0]) => {
  if (request.op === "catalog") return { ok: true, ...(catalog as T) };
  if (request.op === "climate") return { ok: true } as never;
  const unsafe = request.heater === "kerosene" && request.measures.includes("draughtproofing");
  const has = (m: string) => request.measures.includes(m) && !(unsafe && m === "draughtproofing");
  const roof = has("ceiling-insulation");
  const result: Result = {
    night: { outdoorC: 4, indoorC: around(roof ? 15 : 12) },
    lossW: {
      roof: around(roof ? 200 : 900), walls: around(650), windows: around(has("night-curtains") ? 250 : 380),
      floor: around(220), air: around(has("draughtproofing") ? 200 : 520),
    },
    monthlyClp: around(roof ? 48000 : 65000),
    savingClp: around(roof ? 17000 : 3000),
    warmerC: around(roof ? 3 : 0.5),
    monthlyKwh: around(roof ? 300 : 420),
    applied: request.measures.filter(has),
    humidity: { mouldRisk: "medium", indoorRh: around(70) },
    warnings: request.heater === "kerosene" ? [{ code: "combustion", severity: "danger", text: both("La parafina adentro necesita aire: deja ventilación y pon un detector de monóxido.", "Kerosene indoors needs fresh air: keep ventilation and fit a CO alarm.") }] : [],
    blocked: unsafe ? [{ measure: "draughtproofing", reason: both("Sellar con una estufa sin ducto puede matar por monóxido.", "Sealing with an unvented heater can kill through carbon monoxide.") }] : [],
    validated: true,
  };
  return { ok: true, ...(result as T) };
};
