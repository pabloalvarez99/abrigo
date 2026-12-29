import type { Answer, Request } from "./contract";

export type Ask = <T>(request: Request) => Promise<Answer<T>>;

export function workerClient(): Ask {
  const worker = new Worker(new URL("./engine.worker.ts", import.meta.url), { type: "module" });
  const waiting = new Map<number, (answer: never) => void>();
  let next = 0;
  worker.onmessage = ({ data }: MessageEvent<{ id: number; answer: never }>) => {
    waiting.get(data.id)?.(data.answer);
    waiting.delete(data.id);
  };
  worker.onerror = () => {
    for (const resolve of waiting.values()) resolve({ ok: false, error: "engine_failed" } as never);
    waiting.clear();
  };
  return (request) =>
    new Promise((resolve) => {
      waiting.set(++next, resolve);
      worker.postMessage({ id: next, request });
    });
}
