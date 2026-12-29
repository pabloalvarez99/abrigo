#!/usr/bin/env bash
# Every check this repository has. `./ci.sh` runs all of it; GitHub Actions runs its parts side by side:
#   ./ci.sh rust | engine | web | protective <phone|desktop> <es|en> | pages
set -euo pipefail
cd "$(dirname "$0")"
# Never skip: a missing web is a failure, not a shorter run.
[ -f web/package.json ] || { echo "ci: web/package.json is missing" >&2; exit 1; }
# Each part writes how many checks it ran; the gate holds the sum against gate-minimums.json.
export GATE_REPORT="$PWD/target/gate-report.txt"
mkdir -p target && : > "$GATE_REPORT"

rust() {
  cargo fmt --all --check
  cargo clippy --locked --workspace --all-targets -- -D warnings
  # The gate's own tests, then every crate but the engine's, crates/terreno included.
  python3 -B -m unittest discover -s scripts -p 'test_*.py'
  ./scripts/gate.py rust --except abrigo-thermal
  cargo build --locked --workspace --lib --target wasm32-unknown-unknown
  ./scripts/third_party.py --check
  cargo fmt --manifest-path tools/horizon/Cargo.toml --check
  cargo clippy --locked --manifest-path tools/horizon/Cargo.toml --all-targets -- -D warnings
}

# The engine: its long tests, and the same answers natively and in the browser's build.
engine() {
  ./scripts/fetch-bestest.sh
  ./scripts/gate.py rust --only abrigo-thermal
  # The reference cases by name: the crate's count alone would not miss them.
  local cases
  cases=$(cargo test --locked -p abrigo-thermal --test bestest | grep -c '^test case_.* ok$')
  printf 'engine-bestest\t%s\n' "$cases" >> "$GATE_REPORT"
  ./scripts/determinism.sh
}

web() {
  cd web
  npm ci --no-audit --no-fund
  npm run lint
  npm test -- --reporter=default --reporter=json --outputFile.json=../target/vitest.json
  ../scripts/gate.py vitest ../target/vitest.json
  npm run build
  cd ..
}

# The browser checks look at the built page.
build() {
  cd web
  npm ci --no-audit --no-fund
  npm run build
  cd ..
}

protective() {
  (cd web && node scripts/protective.mjs "$1" "$2")
}

pages() {
  local check
  for check in a11y storage life stale-advice offline large-text; do
    (cd web && node "scripts/$check.mjs")
  done
}

case "${1:-all}" in
  all)
    rust
    engine
    web
    for screen in phone desktop; do
      for lang in es en; do protective "$screen" "$lang"; done
    done
    pages
    ./scripts/gate.py check
    ;;
  rust | engine | web) "$1" ;;
  protective)
    build
    protective "$2" "$3"
    ;;
  pages)
    build
    pages
    ;;
  *)
    echo "ci: unknown part: $1" >&2
    exit 1
    ;;
esac
