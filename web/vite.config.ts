import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { defineConfig, type Plugin } from "vite";
import { beforeScript } from "./src/nojs";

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

// The warnings are written into the HTML itself, for when the script is slow or never arrives. The page
// replaces them as soon as it runs.
function written(): Plugin {
  return {
    name: "written",
    transformIndexHtml(html) {
      const empty = '<main id="app"></main>';
      if (!html.includes(empty)) throw new Error("index.html: no empty main to write the warnings into");
      return html.replace(empty, () => `<main id="app">${beforeScript()}</main>`);
    },
  };
}

// The style travels inside the HTML: on a weak signal a separate sheet would hold the warnings back.
// The file is still built, and kept for the offline list.
function inlineStyle(): Plugin {
  return {
    name: "inline-style",
    apply: "build",
    transformIndexHtml: {
      order: "post",
      handler(html, { bundle }) {
        const sheets = Object.values(bundle ?? {}).filter((f) => f.type === "asset" && f.fileName.endsWith(".css"));
        const link = /\s*<link rel="stylesheet"[^>]*>/g;
        if (sheets.length !== 1 || (html.match(link) ?? []).length !== 1) throw new Error("index.html: expected exactly one style sheet");
        return html.replace(link, "").replace("</head>", () => `<style>${String((sheets[0] as { source: string }).source)}</style>\n</head>`);
      },
    },
  };
}

export default defineConfig({
  base: "./",
  plugins: [written(), inlineStyle(), licences(), offline()],
  worker: { format: "es" },
  build: { assetsInlineLimit: 0 },
});
