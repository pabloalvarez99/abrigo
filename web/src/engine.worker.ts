import { call, type Exports } from "./engine";
import url from "./generated/engine.wasm?url";

const wasm = fetch(url)
  .then((r) => r.arrayBuffer())
  .then((bytes) => WebAssembly.instantiate(bytes))
  .then(({ instance }) => instance.exports as unknown as Exports);

self.onmessage = async ({ data }: MessageEvent<{ id: number; request: unknown }>) => {
  try {
    self.postMessage({ id: data.id, answer: call(await wasm, data.request) });
  } catch {
    self.postMessage({ id: data.id, answer: { ok: false, error: "engine_failed" } });
  }
};
