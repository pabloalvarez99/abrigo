#!/usr/bin/env bash
# The native and the WASM build of the engine must agree bit for bit.
set -euo pipefail
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
read -r native cases <<< "$(cargo run --locked --quiet --release -p abrigo-thermal --example determinism)"
cargo build --locked --quiet --release -p abrigo-thermal --example determinism_wasm --target wasm32-unknown-unknown
wasm=$(node -e '
  const bytes = require("fs").readFileSync(process.argv[1]);
  WebAssembly.instantiate(bytes).then(({ instance }) =>
    console.log(BigInt.asUintN(64, instance.exports.digest()).toString()));
' "$target/wasm32-unknown-unknown/release/examples/determinism_wasm.wasm")
echo "native $native"
echo "wasm   $wasm"
[ -n "$native" ] && [ "$native" = "$wasm" ]
# For the gate: how many assessments agreed bit for bit.
if [ -n "${GATE_REPORT:-}" ]; then printf 'engine-determinism\t%s\n' "$cases" >> "$GATE_REPORT"; fi
