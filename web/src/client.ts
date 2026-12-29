import type { Answer, Request } from "./contract";

export type Ask = <T>(request: Request) => Promise<Answer<T>>;

/** `restarted` runs when a dead worker is replaced: whatever it held is gone. */
export function workerClient(restarted: () => void): Ask {
  const waiting = new Map<number, (answer: never) => void>();
  let worker: Worker | null = null;
  let started = false;
  let next = 0;
  const start = () => {
    const w = new Worker(new URL("./engine.worker.ts", import.meta.url), { type: "module" });
    w.onmessage = ({ data }: MessageEvent<{ id: number; answer: never }>) => {
      waiting.get(data.id)?.(data.answer);
      waiting.delete(data.id);
    };
    w.onerror = () => {
      w.terminate();
      worker = null;
      for (const resolve of waiting.values()) resolve({ ok: false, error: "engine_failed" } as never);
      waiting.clear();
    };
    return w;
  };
  return (request) =>
    new Promise((resolve) => {
      if (!worker) {
        if (started) restarted();
        started = true;
        worker = start();
      }
      waiting.set(++next, resolve);
      worker.postMessage({ id: next, request });
    });
}
