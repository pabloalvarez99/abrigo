// What the built page says before its script: written into index.html by vite.config.ts from the same
// words the script writes, so that a warning added to LIFE appears there by itself.
import { STRINGS } from "./i18n";
import { OWN_SLEEP, WARNINGS } from "./life";
import { LEAVE } from "./symptoms";

/** The order below the short top: the worst first. A warning not named here comes after these. */
const FIRST = ["co-brazier", "co-indoors", "co-open", "co-unknown"];

const esc = (text: string) => text.replaceAll("&", "&amp;").replaceAll("<", "&lt;");
const dial = (text: string) => esc(text).replace(/\b13[12]\b/g, '<a href="tel:$&">$&</a>');

export function beforeScript(): string {
  const codes = [...FIRST, ...Object.keys(WARNINGS).filter((c) => !FIRST.includes(c))];
  const said = (lang: "es" | "en") => {
    const s = STRINGS[lang];
    // For the first screen: leaving and calling, then what not to seal. What follows once out may be below.
    const top = [dial(LEAVE[lang]), esc(s.monoxide), dial(s.emergency.slice(LEAVE[lang].length + 1))].map((t) => `<p><b>${t}</b></p>`);
    const detail = codes.map((code) => `<p>${dial(WARNINGS[code]!.text[lang])} <a href="${esc(WARNINGS[code]!.url)}">${esc(OWN_SLEEP.includes(code) ? s.relatedPage : s.guide)}</a></p>`);
    // The other language is below all of this one: the way down is on the first screen.
    const other = lang === "es" ? `<p><a href="#en" lang="en">English</a></p>\n` : "";
    return `<div lang="${lang}"${lang === "en" ? ' id="en"' : ""}>\n${other}${[...top, ...detail].join("\n")}\n</div>`;
  };
  return `<section class="nojs">\n${said("es")}\n${said("en")}\n</section>`;
}
