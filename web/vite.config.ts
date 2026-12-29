import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { defineConfig, type Plugin } from "vite";
import { LIFE, OWN_SLEEP } from "./src/life";

// Writes sw.js with the exact files of this build, so the page works offline after one visit.
// The page ships the WASM, so it ships the licences that travel with it.
function licences(): Plugin {
  return {
    name: "licences",
    apply: "build",
    generateBundle() {
      for (const [from, fileName] of [["../LICENSE", "LICENSE.txt"], ["../THIRD_PARTY.md", "THIRD_PARTY.txt"]] as const) {
        this.emitFile({ type: "asset", fileName, source: readFileSync(new URL(from, import.meta.url), "utf8") });
      }
    },
  };
}

function offline(): Plugin {
  return {
    name: "offline",
    apply: "build",
    generateBundle(_, bundle) {
      const files = ["./", ...Object.keys(bundle).filter((f) => f !== "index.html")];
      const version = createHash("sha256").update(files.join()).update(JSON.stringify(Object.values(bundle).map((c) => (c.type === "chunk" ? c.code : String(c.source.length))))).digest("hex").slice(0, 12);
      const source = readFileSync(new URL("src/sw.js", import.meta.url), "utf8")
        .replace("__VERSION__", version)
        .replace("__FILES__", JSON.stringify(files));
      this.emitFile({ type: "asset", fileName: "sw.js", source });
    },
  };
}

// The life warnings are written into the HTML itself, in both languages, for when the script never
// arrives. The page replaces them as soon as it runs.
function fallback(): Plugin {
  const said = (lang: "es" | "en", lead: string, guide: string, related: string) =>
    `<div lang="${lang}"><p><b>${lead}</b></p>${Object.entries(LIFE)
      .map(([code, w]) => `<p>${w.text[lang].replaceAll("&", "&amp;").replaceAll("<", "&lt;")} <a href="${w.url}">${OWN_SLEEP.includes(code) ? related : guide}</a></p>`)
      .join("")}</div>`;
  return {
    name: "fallback",
    transformIndexHtml(html) {
      const empty = '<main id="app"></main>';
      if (!html.includes(empty)) throw new Error("index.html: no empty main to write the warnings into");
      return html.replace(
        empty,
        `<main id="app"><section class="nojs">${said("es", "Si usas brasero, parafina o gas adentro, lee esto:", "Guía oficial", "Página oficial relacionada (lo de dormir es consejo nuestro, no de ella)")}${said("en", "If you use a brazier, paraffin or gas indoors, read this:", "Official guide", "Related official page (the advice about sleeping is ours, not theirs)")}</section></main>`,
      );
    },
  };
}

export default defineConfig({
  base: "./",
  plugins: [fallback(), licences(), offline()],
  worker: { format: "es" },
  build: { assetsInlineLimit: 0 },
});
