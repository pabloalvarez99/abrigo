#!/usr/bin/env bash
# Size against time and memory: one simulated year per house, one thread.
# Also the latency of one tap on the page (a full `assess`). Writes docs/scale.csv.
set -euo pipefail
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
cargo build --locked --release -p abrigo-thermal --example scale --example latency
mkdir -p docs
{
  echo "# $(nproc) threads available, 1 used; $(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 | xargs)"
  echo "# $("$target/release/examples/latency")"
  echo "houses,seconds,ms_per_house,peak_mib,mean_kwh"
  for n in 1 10 100 1000 10000; do "$target/release/examples/scale" "$n"; done
} | tee docs/scale.csv
