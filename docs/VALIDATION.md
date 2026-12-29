# Validation of the thermal engine

Reproduce: `cargo test -p abrigo-thermal --test bestest -- --nocapture`
(needs `scripts/fetch-bestest.sh` once). Exact solutions: `--test exact`.

## BESTEST 1995 (NREL/TP-472-6231), eight reference programs

All fourteen figures fall inside the published ranges, with no tuning.

| | case 600 | range | case 900 | range |
|---|---|---|---|---|
| Heating, MWh | 5.206 | 4.296 – 5.709 | 1.661 | 1.170 – 2.041 |
| Cooling, MWh | 6.976 | 6.137 – 7.964 | 2.616 | 2.132 – 3.415 |
| Peak heating, kW | 3.996 | 3.437 – 4.354 | 3.481 | 2.850 – 3.797 |
| Peak cooling, kW | 6.536 | 5.965 – 6.812 | 3.451 | 2.888 – 3.567 |
| Free float minimum, °C | -18.6 | -18.8 – -10.0 | -4.0 | -6.4 – -1.6 |
| Free float maximum, °C | 68.6 | 64.9 – 69.8 | 43.2 | 41.8 – 44.8 |
| Free float mean, °C | 25.4 | 24.2 – 25.9 | 25.4 | 24.5 – 25.9 |

**600FF minimum is near the edge.** Longwave loss to the clear sky is about
1.2 K of it (tested). We sit with the colder programs (DOE2 -18.8, TASE -18.5,
SRES/SUN -18.0); ESP gives -15.6. The range's warm end, -10.0, is one program
(SERIRES) far from the other seven. The rest of the difference is unexplained.

## Against newer ASHRAE 140 results: not met in full

ASHRAE Standard 140 has since revised the case definitions and the weather
file, so the numbers are not directly comparable. The acceptance values quoted
in the LBNL Modelica Buildings library
(`ThermalZones/Detailed/Validation/BESTEST`) are narrower, and our figures for
the **1995** inputs would fall outside several of them:

| | ours | newer |
|---|---|---|
| 600 cooling, MWh | 6.98 | 5.00 – 6.83 |
| 600 heating, MWh | 5.21 | 3.75 – 4.98 |
| 600FF minimum, °C | -18.6 | -13.8 – -9.9 |

Running the revised cases is pending. Until then the claim is exactly
"inside BESTEST 1995", nothing more.

## Real consumption

`cargo test -p abrigo-thermal --test real_data -- --nocapture`: the reference
house against the national survey, unfitted. Santiago 1.52, Concepción 0.91,
Temuco 0.83, Puerto Montt 0.59, Coyhaique 0.98 (simulated / surveyed).
