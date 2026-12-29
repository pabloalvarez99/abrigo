#!/usr/bin/env bash
# Every check this repository has. GitHub Actions runs this same file.
set -euo pipefail
cd "$(dirname "$0")"
# Never skip: a missing web is a failure, not a shorter run.
[ -f web/package.json ] || { echo "ci: web/package.json is missing" >&2; exit 1; }
# Each part writes how many checks it ran; the last line holds that against gate-minimums.json.
export GATE_REPORT="$PWD/target/gate-report.txt"
mkdir -p target && : > "$GATE_REPORT"
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
./scripts/fetch-bestest.sh
# The gate's own tests, then every crate, crates/terreno included (outside the workspace).
python3 -B -m unittest discover -s scripts -p 'test_*.py'
./scripts/gate.py rust
cargo build --locked --workspace --lib --target wasm32-unknown-unknown
./scripts/determinism.sh
./scripts/third_party.py --check
cargo fmt --manifest-path tools/horizon/Cargo.toml --check
cargo clippy --locked --manifest-path tools/horizon/Cargo.toml --all-targets -- -D warnings
cd web
npm ci --no-audit --no-fund
npm run lint
npm test -- --reporter=default --reporter=json --outputFile.json=../target/vitest.json
../scripts/gate.py vitest ../target/vitest.json
npm run build
npm run e2e
cd ..
./scripts/gate.py check
