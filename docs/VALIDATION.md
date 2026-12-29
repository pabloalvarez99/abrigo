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

## Revised ASHRAE 140: partly run, four figures outside

The claim on the page and in the README is **14 of 14 in BESTEST 1995, and 13
of 14 in an approximation of the revised version**.

The 13 of 14 is with the revised inputs and 0.5 air changes an hour, the figure
for a program that, like this one, corrects air density for altitude (0.414 is
for programs at standard density; using it corrects twice and gives 14 of 14).
The one that fails is **case 900 annual heating: 1.823 MWh, maximum 1.814**.
That revised fixture also still has a 10 °C underfloor boundary where the
specification asks for outside air. Found by an outside review on branch `sol`.

The table below is a different, earlier run: revised weather only.

Run with the revised weather year (Denver TMY3) and every other input still as
in 1995, against the reference ranges quoted in the LBNL Modelica Buildings
library (`ThermalZones/Detailed/Validation/BESTEST`). Reproduce:
`cargo test -p abrigo-thermal --test bestest revised -- --nocapture`.

| figure | ours | newer range | outside by |
|---|---|---|---|
| 600 heating, MWh | 5.01 | 3.99 – 4.50 | +0.51 (11 % over) |
| 600 cooling, MWh | 6.35 | 5.43 – 6.16 | +0.18 (3 % over) |
| 900 heating, MWh | 2.04 | 1.38 – 1.81 | +0.23 (13 % over) |
| 900 peak heating, kW | 2.87 | 2.44 – 2.78 | +0.09 (3 % over) |

The other ten are inside, among them the 600FF minimum (-12.6 in -13.8 – -9.9),
so its place near the edge in 1995 came mostly with that weather file.

**This is not the revised standard.** We do not have its text. The newer cases
also change the window and compute surface convection hour by hour, where we
keep the 1995 window and fixed coefficients; that is the likely source of the
excess heating, not yet shown. Read it as: annual heating may be about a tenth
high against current reference programs.

## Blind check against measured consumption: 4 of 5 inside

The engine's range was fixed and its hash published before the measured figures
were revealed (`crates/thermal/examples/blind.rs`; cases, predictions and
figures with their sources in `docs/blind/`). kWh of fuel a year:

| case | measured | predicted low – high | mid / measured | |
|---|---|---|---|---|
| Temuco, wood | 13,338 | 5,966 – 16,114 | 0.80 | inside |
| Coyhaique, pellet | 14,083 | 9,348 – 20,856 | 1.06 | inside |
| Coyhaique, wood | 28,509 | 12,225 – 27,273 | 0.68 | above |
| Puerto Montt, wood | 19,473 | 7,483 – 19,625 | 0.67 | inside, barely |
| Concepción, wood | 7,382 | 3,486 – 11,248 | 0.93 | inside |

Read it for what it is: five survey means, not houses; wide ranges (the top is
2.2 to 3.2 times the bottom); the middle runs low in all four wood cases, which
may be cooking on the stove (not modelled) but that is not shown. It rules out a
gross error and does not establish accuracy. National CDT figures by zone had
been read earlier in the project.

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

## Speed, for a whole comuna

`scripts/scale.sh` writes `docs/scale.csv`: one simulated year per house. On a
Ryzen 7 7700X that was already busy (load 32 on 16 threads) it did 17 houses a
second on one thread and 150 on sixteen, about 11 minutes for 100,000 houses,
in under 70 MiB. The mean is identical for every thread count. An idle machine
should do better; it has not been measured with this version.

## Summer heat: simulated, not measured

`cargo run --release -p abrigo-thermal --example summer`: hours above 27 °C in
December to February, house running free. Shade outside the windows removes
most of them; opening at night helps much less, least of all in the light timber
house. Nothing here has been compared with a measured house. The figures assume
windows shut by day and no shade from neighbours or trees, so they lean high,
and the strength of each habit (sun let through, air changes) is assumed.
Shade left up in winter adds heating, 5 to 20 % of July in the examples read:
it must come down.
