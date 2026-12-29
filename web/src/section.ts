// The architect's cross-section. Heat is the only thing that glows.
import { ELEMENTS, type Element } from "./contract";

// Where each element leaks: short paths crossing the envelope, outwards.
const LEAKS: Record<Element, string[]> = {
  roof: ["M122 112 l-22 -40", "M172 82 l-12 -44", "M228 82 l12 -44", "M278 112 l22 -40"],
  walls: ["M74 182 h-46", "M74 252 h-46", "M326 252 h46"],
  windows: ["M326 170 h48", "M326 190 h54", "M326 210 h48"],
  floor: ["M130 280 v34", "M200 280 v34", "M270 280 v34"],
  air: ["M74 214 q-24 -8 -52 4", "M76 138 q-24 -18 -48 -8", "M324 136 q26 -18 50 -8"],
};

const LABELS: Record<Element, [number, number]> = {
  roof: [200, 22], walls: [34, 164], windows: [362, 150], floor: [200, 338], air: [40, 116],
};

/** Glow strength in 0..1, relative to the worst leak of the house before any upgrade. */
export function strength(watts: number, scale: number): number {
  if (!(scale > 0) || !(watts > 0)) return 0;
  return Math.min(1, watts / scale);
}

export function sectionSvg(): string {
  const leaks = ELEMENTS.map(
    (e) =>
      `<g class="leak" data-leak="${e}"><path class="halo" d="${LEAKS[e].join(" ")}"/><path class="core" d="${LEAKS[e].join(" ")}"/></g>`,
  ).join("");
  const labels = ELEMENTS.map((e) => {
    const [x, y] = LABELS[e];
    return `<text x="${x}" y="${y}" data-label="${e}"></text>`;
  }).join("");
  return `<svg viewBox="-6 0 412 348" role="img">
<defs><filter id="soft" x="-60%" y="-60%" width="220%" height="220%"><feGaussianBlur stdDeviation="7"/></filter>
<radialGradient id="inside" cx="20%" cy="80%" r="90%"><stop offset="0" stop-color="#ff9d3c" stop-opacity=".75"/><stop offset="1" stop-color="#ff6a13" stop-opacity=".08"/></radialGradient>
<pattern id="hatch" width="7" height="7" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><path d="M0 0v7" class="thin"/></pattern></defs>
<rect x="10" y="280" width="380" height="26" fill="url(#hatch)"/>
<rect class="warmth" x="86" y="150" width="228" height="120" fill="url(#inside)"/>
${leaks}
<g class="ink">
<path d="M10 280H390"/>
<path d="M54 140 200 58 346 140 M66 146 200 70 334 146"/>
<path d="M74 140H326 M74 150H326"/>
<path d="M74 140V280 M86 150V270 M314 150V160 M326 140V160 M314 220V270 M326 220V280 M74 270H326"/>
<path d="M314 160H326 M314 220H326 M318 160V220 M322 160V220"/>
<path d="M200 84V140 M140 118V140 M260 118V140" class="thin"/>
<circle cx="236" cy="200" r="11"/><path d="M236 211v30l-16 29 M236 241l16 29 M236 222l-19 12 M236 222l19 12"/>
</g>
<rect class="insulation" x="86" y="141" width="228" height="8"/>
<g class="stove ink"><rect x="104" y="232" width="40" height="38" rx="2"/><path d="M112 242h24 M112 250h24 M112 258h24"/><path class="flue" d="M124 232V36"/></g>
<g class="labels">${labels}</g>
</svg>`;
}
