#!/usr/bin/env bash
# Size against time and memory: one simulated year per house. Also the latency
# of one tap on the page (a full `assess`). Writes docs/scale.csv and checks that
# the result does not depend on the number of threads.
set -euo pipefail
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
cargo build --locked --release -p abrigo-thermal --example scale --example latency
mkdir -p docs
{
  echo "# $(nproc) threads available; $(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2 | xargs)"
  echo "# load average when measured: $(cut -d' ' -f1-3 /proc/loadavg)"
  echo "# $("$target/release/examples/latency")"
  echo "houses,threads,seconds,houses_per_s,peak_mib,mean_kwh"
  for n in 10 100 1000; do "$target/release/examples/scale" "$n" 1; done
  for t in 2 4 8 16; do "$target/release/examples/scale" 1000 "$t"; done
  "$target/release/examples/scale" "${BIG:-10000}" 16
} | tee docs/scale.csv
if [ "$(awk -F, '$1==1000 {print $6}' docs/scale.csv | sort -u | wc -l)" != 1 ]; then
  echo "the result depends on the thread count" >&2
  exit 1
fi
