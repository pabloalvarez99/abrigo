// What the built page says before its script: written into index.html by vite.config.ts from the same
// words the script writes, so that a warning added to LIFE appears there by itself.
import { STRINGS } from "./i18n";
import { LIFE, OWN_SLEEP } from "./life";

/** The order below the short top: the worst first. A warning not named here comes after these. */
const FIRST = ["co-brazier", "co-indoors"];

const esc = (text: string) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
const dial = (text: string) => esc(text).replaceAll("131", '<a href="tel:131">131</a>');

export function beforeScript(): string {
  const codes = [...FIRST, ...Object.keys(LIFE).filter((c) => !FIRST.includes(c))];
  const said = (lang: "es" | "en") => {
    const s = STRINGS[lang];
    // What saves a life, short, for the first screen.
    const top = [dial(s.emergency), esc(s.flueFirst), esc(s.monoxide)].map((t) => `<p><b>${t}</b></p>`);
    // Nobody has said which heater they have: the unvented one is said as a condition.
    const detail = codes.map((code) => `<p>${dial(code === "co-indoors" ? s.indoorsIf : LIFE[code]!.text[lang])} <a href="${esc(LIFE[code]!.url)}">${esc(OWN_SLEEP.includes(code) ? s.relatedPage : s.guide)}</a></p>`);
    return `<div lang="${lang}">\n${[...top, ...detail].join("\n")}\n</div>`;
  };
  return `<section class="nojs">\n${said("es")}\n${said("en")}\n</section>`;
}
