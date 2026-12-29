#!/usr/bin/env bash
# Weather files for the BESTEST cases, as converted by the Modelica Buildings
# Library: "DRYCOLD" (1995 definitions) and Denver TMY3 (revised ASHRAE 140).
# They are not committed; the tests read them from .cache/.
set -euo pipefail
cd "$(dirname "$0")/.."
base=https://raw.githubusercontent.com/lbl-srg/modelica-buildings/master/Buildings/Resources/weatherdata
# macOS may only have `shasum`.
sum_of() {
  if command -v sha256sum >/dev/null; then sha256sum "$1"; else shasum -a 256 "$1"; fi | cut -c1-64
}
fetch() {
  local out=.cache/$1 sum=$3
  if [ ! -f "$out" ] || [ "$(sum_of "$out")" != "$sum" ]; then
    mkdir -p .cache
    curl -sSfL --retry 3 -o "$out" "$base/$2"
    [ "$(sum_of "$out")" = "$sum" ] || { echo "fetch-bestest: wrong checksum for $out" >&2; exit 1; }
  fi
  # For the gate: one more reference file that is there and is the right one.
  if [ -n "${GATE_REPORT:-}" ]; then printf 'engine-reference-files/%s\t1\n' "$1" >> "$GATE_REPORT"; fi
}
fetch DRYCOLD.mos DRYCOLD.mos \
  5639ab7576d81c8fd5a843e35b822467a438f6bf8db544984746a0850eb01de1
fetch DENVER-TMY3.mos USA_CO_Denver.Intl.AP.725650_TMY3.mos \
  13f5a77b445b558dd162880a98e00ecaffe3bf567d88ca8581dfa88b589fbb48
