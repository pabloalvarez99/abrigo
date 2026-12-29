// Line drawings of what people light indoors, so a question is recognised before it is read.
import type { Flame } from "./contract";

const draw = (paths: string) => `<svg viewBox="0 0 32 32" width="40" height="40" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${paths}</svg>`;

// Round paraffin heater: tank, mesh chimney and handle.
const paraffin = draw('<path d="M8 22h16v6H8zM10 10h12v12H10zM13 12v8M16 12v8M19 12v8M11 10q5-9 10 0"/>');
// Rolling gas heater: panel in front, cylinder behind, wheels.
const gas = draw('<path d="M5 9h15v18H5zM8 12h9v9H8zM20 15h4q3 0 3 3v9h-7M8 29v1M17 29v1M24 29v1"/>');
// Wood stove: firebox, door, flue and legs.
const wood = draw('<path d="M6 13h20v13H6zM11 16h10v7H11zM19 13V3h5v10M9 26v4M23 26v4M16 22q-3-2 0-5 3 3 0 5"/>');
const brazier = draw('<path d="M4 18h24q-2 8-12 8T4 18zM10 25l-3 5M22 25l3 5M11 15q-2-3 1-6 0 3 2 3 0-5 4-8-1 5 2 7 3 2 0 4"/>');
const waterHeater = draw('<path d="M9 3h14v22H9zM13 16h6v5h-6zM16 20q-2-1 0-3 2 2 0 3M12 25v5M20 25v5M13 7h6"/>');
const cooker = draw('<path d="M5 11h22v18H5zM5 16h22M9 20h14v6H9zM8 8h6M18 8h6M9 14h1M14 14h1"/>');

export const ICONS: Record<Flame, string> = { brazier, otherStove: paraffin + gas + wood, gasCooker: cooker, waterHeater };
