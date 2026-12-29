#!/usr/bin/env bash
# Weather file for the BESTEST cases: the BESTEST "DRYCOLD" typical year
# (Denver, NREL), as converted by the Modelica Buildings Library. It is not
# committed; the tests read it from .cache/.
set -euo pipefail
cd "$(dirname "$0")/.."
out=.cache/DRYCOLD.mos
sum=5639ab7576d81c8fd5a843e35b822467a438f6bf8db544984746a0850eb01de1
if [ ! -f "$out" ] || ! echo "$sum  $out" | sha256sum --check --quiet; then
  mkdir -p .cache
  curl -sSfL --retry 3 -o "$out" \
    https://raw.githubusercontent.com/lbl-srg/modelica-buildings/master/Buildings/Resources/weatherdata/DRYCOLD.mos
  echo "$sum  $out" | sha256sum --check --quiet
fi
