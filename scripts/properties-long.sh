#!/usr/bin/env bash
# The property tests with many more cases than the everyday suite runs.
# PROPERTIES_TIMES sets how many times more (default 10).
set -euo pipefail
cd "$(dirname "$0")/.."
export PROPERTIES_TIMES="${PROPERTIES_TIMES:-10}"
for crate in thermal calibration economics bindings; do
  cargo test --locked -p "abrigo-$crate" --test properties
done
# The page: the written figures, then random taps on the built page.
(cd web && npm test -- properties && npm run build && node scripts/properties.mjs)
