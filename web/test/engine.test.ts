import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { call, type Exports } from "../src/engine";

const bytes = readFileSync(new URL("../src/generated/engine.wasm", import.meta.url));

describe("the real WASM engine", () => {
  it("answers through the raw ABI, repeatedly", async () => {
    const { instance } = await WebAssembly.instantiate(bytes);
    const wasm = instance.exports as unknown as Exports;
    for (let i = 0; i < 200; i++) {
      expect(call(wasm, { v: 1, op: "nope", pad: "ñ".repeat(i * 100) })).toEqual({ ok: false, error: "unknown_op" });
    }
  });
});
