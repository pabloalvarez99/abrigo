#!/usr/bin/env bash
# Weather files for the BESTEST cases, as converted by the Modelica Buildings
# Library: "DRYCOLD" (1995 definitions) and Denver TMY3 (revised ASHRAE 140).
# They are not committed; the tests read them from .cache/.
set -euo pipefail
cd "$(dirname "$0")/.."
base=https://raw.githubusercontent.com/lbl-srg/modelica-buildings/master/Buildings/Resources/weatherdata
fetch() {
  local out=.cache/$1 sum=$3
  if [ ! -f "$out" ] || ! echo "$sum  $out" | sha256sum --check --quiet; then
    mkdir -p .cache
    curl -sSfL --retry 3 -o "$out" "$base/$2"
    echo "$sum  $out" | sha256sum --check --quiet
  fi
  # For the gate: one more reference file that is there and is the right one.
  if [ -n "${GATE_REPORT:-}" ]; then printf 'engine-reference-files/%s\t1\n' "$1" >> "$GATE_REPORT"; fi
}
fetch DRYCOLD.mos DRYCOLD.mos \
  5639ab7576d81c8fd5a843e35b822467a438f6bf8db544984746a0850eb01de1
fetch DENVER-TMY3.mos USA_CO_Denver.Intl.AP.725650_TMY3.mos \
  13f5a77b445b558dd162880a98e00ecaffe3bf567d88ca8581dfa88b589fbb48
