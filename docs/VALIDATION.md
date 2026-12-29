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

The reference brick house, unfitted, against CDT/In-Data 2019 table 75 (survey
of 2018). Reproduce: `cargo test -p abrigo-thermal --test real_data -- --nocapture`
and `cargo run --release -p abrigo-thermal --example gap`.

The survey gives two yardsticks: what the usual heater alone burns, and what a
heating home of the zone burns with all its appliances. The simulation is all
the heat of one home, so the second is the closer one.

| city | simulated / surveyed home | / one appliance |
|---|---|---|
| Santiago | 0.87 | 1.52 |
| Concepción | 1.29 | 0.91 |
| Temuco | 0.90 | 0.83 |
| Puerto Montt | 0.64 | 0.59 |
| Coyhaique | 0.68 | 0.98 |

The test holds each city between the two yardsticks, within 25 %; Puerto Montt
falls below both.

Each row below changes **one** thing, ratio to the whole home:

| change | Santiago | Puerto Montt |
|---|---|---|
| none | 0.87 | 0.64 |
| whole floor heated | 1.26 | 0.66 |
| one room heated (20 % of floor) | 0.47 | 0.20 |
| thermostat 16 °C / 21 °C | 0.41 / 1.27 | 0.36 / 0.85 |
| heating 5 h / 07-23 | 0.59 / 1.25 | 0.48 / 0.89 |
| surveyed mean floor area (89.7 / 80.1 m²) | 1.07 | 0.79 |
| timber house | 0.97 | 0.68 |
| weather 2 K warmer | 0.59 | 0.47 |
| stove 25 % less efficient | 1.16 | 0.85 |
| heater twice as strong | 0.98 | 0.68 |

**Santiago.** The 1.5-2.2 first reported was mostly a mismatch of yardsticks:
a whole house against one appliance, where many homes run two. What is left is
within what hours, temperature and weather move it, so it cannot be narrowed
further with these data.

**Puerto Montt: unexplained, published as it is.** No single change closes it.
The survey's own figures mean a wood stove at its nominal 8.5 kW for 2,518 hours
a year, about nine hours a day at full power over nine months: far more than the
seven assumed hours. That points to stoves that are not let go out, in larger
homes, with wet wood, but we have no measurement of hours, indoor temperature or
wood moisture there, and we did not tune anything to match. Firewood gathered
outside the market would raise real use, not lower it, so it cannot close the gap.

## Damp and mould: not validated

The moisture balance is checked against its own steady solutions only. It gives
high night-time indoor humidity (often 75-95 %) and has not been compared with
any measured house. Use it to compare a house before and after, never as a
reading of how humid a home is.
