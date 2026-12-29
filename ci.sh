#!/usr/bin/env bash
# Every check this repository has. GitHub Actions runs this same file.
set -euo pipefail
cd "$(dirname "$0")"
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
./scripts/fetch-bestest.sh
cargo test --locked --workspace
cargo build --locked --workspace --lib --target wasm32-unknown-unknown
./scripts/determinism.sh
./scripts/third_party.py --check
cargo fmt --manifest-path tools/horizon/Cargo.toml --check
cargo clippy --locked --manifest-path tools/horizon/Cargo.toml --all-targets -- -D warnings
if [ -f web/package.json ]; then
  cd web
  npm ci --no-audit --no-fund
  npm run lint
  npm test
  npm run build
  npm run e2e
fi
