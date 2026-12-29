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
  ./scripts/gate.py unittest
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
  ./scripts/gate.py cargo engine-bestest -- -p abrigo-thermal --test bestest case_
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
  built=1
}

# The browser checks look at the built page; one build serves the whole run.
build() {
  [ -z "${built:-}" ] || return 0
  cd web
  npm ci --no-audit --no-fund
  npm run build
  cd ..
  built=1
}

# A check script of web/scripts, noted so that the gate sees that none was left out.
script() {
  local name=$1
  shift
  (cd web && node "scripts/$name" "$@")
  printf 'ran:web/scripts/%s\t1\n' "$name" >> "$GATE_REPORT"
}

protective() {
  build
  script protective.mjs "$1" "$2"
  if [ "$1" = phone ]; then script refusal.mjs "$2"; fi
}

pages() {
  local check
  build
  for check in a11y storage life stale-advice offline large-text; do
    script "$check.mjs"
  done
}

# gate-parts.txt is the one list of parts: a whole run takes them all, and the gate
# fails unless gate.yml starts exactly those.
# Not `mapfile`: the bash that macOS ships (3.2) does not have it.
parts=()
while IFS= read -r line || [ -n "$line" ]; do parts+=("$line"); done < gate-parts.txt

run() {
  case "$1" in
    rust | engine | web | pages) "$1" ;;
    "protective "*)
      local words
      read -ra words <<< "$1"
      protective "${words[1]}" "${words[2]}"
      ;;
    *)
      echo "ci: unknown part: $1" >&2
      exit 1
      ;;
  esac
}

if [ $# -eq 0 ]; then
  for part in "${parts[@]}"; do run "$part"; done
  ./scripts/gate.py check
else
  # A job of gate.yml may hold several parts, joined by +.
  IFS=+ read -ra asked <<< "$*"
  for part in "${asked[@]}"; do
    read -ra words <<< "$part"
    run "${words[*]}"
  done
fi
