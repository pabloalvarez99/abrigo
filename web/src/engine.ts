// Talks to the WASM exports of crates/bindings.
export interface Exports {
  memory: WebAssembly.Memory;
  abrigo_alloc(len: number): number;
  abrigo_free(ptr: number, len: number): void;
  abrigo_call(ptr: number, len: number): bigint;
}

export function call(wasm: Exports, request: unknown): unknown {
  const input = new TextEncoder().encode(JSON.stringify(request));
  const inPtr = wasm.abrigo_alloc(input.length);
  new Uint8Array(wasm.memory.buffer, inPtr, input.length).set(input);
  const packed = wasm.abrigo_call(inPtr, input.length);
  wasm.abrigo_free(inPtr, input.length);
  const outPtr = Number(packed >> 32n);
  const outLen = Number(packed & 0xffffffffn);
  // Memory may have grown during the call: take the view afterwards.
  const text = new TextDecoder().decode(new Uint8Array(wasm.memory.buffer, outPtr, outLen));
  wasm.abrigo_free(outPtr, outLen);
  return JSON.parse(text);
}
