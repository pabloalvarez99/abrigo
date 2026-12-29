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

/** One drawing per answer to «which stove do you have?». */
export const STOVE_DRAWINGS: Record<string, string> = {
  certified: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M14 4h4v8"/><rect x="7" y="12" width="18" height="14" rx="2"/><path d="M9 26v3M23 26v3M12 19l3 3 5-6"/></svg>`,
  double: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M14 4h4v8"/><rect x="7" y="12" width="18" height="14" rx="2"/><path d="M9 26v3M23 26v3M10 16h12"/><rect x="11" y="19" width="10" height="4"/></svg>`,
  single: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M14 4h4v8"/><rect x="7" y="12" width="18" height="14" rx="2"/><path d="M9 26v3M23 26v3"/><rect x="11" y="16" width="10" height="7"/></svg>`,
  cooker: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M24 3v11"/><rect x="4" y="14" width="24" height="13"/><path d="M7 27v3M25 27v3M8 11h8M10 11v3M14 11v3"/><rect x="7" y="18" width="8" height="6"/><path d="M19 19h6M19 23h6"/></svg>`,
  salamander: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M16 3v7"/><path d="M10 13c0-4 12-4 12 0v11c0 4-12 4-12 0z"/><path d="M12 27l-2 3M20 27l2 3M10 17h12"/><circle cx="16" cy="22" r="2.5"/></svg>`,
  fireplace: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M4 28V8h24v20M3 8h26M9 28V16h14v12"/><path d="M16 27c-3 0-4-3-1-6 0 2 1 2 2 1 2 2 2 5-1 5z"/></svg>`,
  pellet: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M16 3v5"/><rect x="8" y="8" width="16" height="20" rx="2"/><path d="M8 13h16M11 28v2M21 28v2"/><circle cx="13" cy="21" r="1"/><circle cx="17" cy="23" r="1"/><circle cx="19" cy="19" r="1"/></svg>`,
  unknown: `<svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><circle cx="16" cy="16" r="12"/><path d="M12.5 12.5c0-5 7-5 7 0 0 3-3.500 3-3.500 6M16 22.500v1"/></svg>`,
};
