import { call, type Exports } from "./engine";
import url from "./generated/engine.wasm?url";

let engine: Promise<Exports> | null = null;

/** A failed download is tried again on the next request. */
function load(): Promise<Exports> {
  engine ??= fetch(url)
    .then((r) => (r.ok ? r.arrayBuffer() : Promise.reject()))
    .then((bytes) => WebAssembly.instantiate(bytes))
    .then(({ instance }) => instance.exports as unknown as Exports)
    .catch((e) => {
      engine = null;
      throw e;
    });
  return engine;
}

self.onmessage = async ({ data }: MessageEvent<{ id: number; request: unknown }>) => {
  try {
    self.postMessage({ id: data.id, answer: call(await load(), data.request) });
  } catch {
    self.postMessage({ id: data.id, answer: { ok: false, error: "engine_failed" } });
  }
};
