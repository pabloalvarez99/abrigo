// Builds the engine to WebAssembly and places it where Vite can import it.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const run = (args) => execFileSync("cargo", args, { cwd: root, stdio: ["ignore", "pipe", "inherit"] });
run(["build", "--locked", "--release", "-p", "abrigo-bindings", "--target", "wasm32-unknown-unknown"]);
const { target_directory: target } = JSON.parse(run(["metadata", "--locked", "--no-deps", "--format-version", "1"]));
const out = new URL("../src/generated/", import.meta.url);
mkdirSync(out, { recursive: true });
copyFileSync(`${target}/wasm32-unknown-unknown/release/abrigo_bindings.wasm`, new URL("engine.wasm", out));
