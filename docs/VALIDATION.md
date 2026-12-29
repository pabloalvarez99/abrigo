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

## Revised ASHRAE 140: why four figures fell outside

The claim on the page stays **BESTEST 1995** and no more.

With the revised weather year (Denver TMY3) and every other input as in 1995,
four of fourteen figures are above the ranges quoted in the LBNL Modelica
Buildings library. Then each input that library's case files change was applied,
alone and together, without choosing any value to fit
(`cargo test -p abrigo-thermal --test bestest at_a_time -- --nocapture`):

| change alone | 600 heating | 600 cooling | 900 heating | 900 peak heating |
|---|---|---|---|---|
| none (1995 inputs) | **5.01** | **6.35** | **2.04** | **2.87** |
| revised glass, solar | **5.04** | 6.02 | **2.15** | **2.88** |
| revised glass, U 2.82 (our calculation) | **4.87** | **6.42** | **1.93** | **2.81** |
| 0.414 air changes | **4.78** | **6.42** | **1.86** | 2.76 |
| convection from temperature difference | **4.59** | 6.04 | **1.84** | 2.78 |
| all four | 4.26 | 5.86 | 1.64 | 2.62 |
| newer range | 3.99–4.50 | 5.43–6.16 | 1.38–1.81 | 2.44–2.78 |

Bold is outside. With all four, **all fourteen figures are inside**.

Causes, by what the result cannot do without:

- **Heating** (both cases): mostly our fixed room convection coefficients, then
  the air change figure.
- **600 cooling**: the old glass, which lets in more sun.
- The glass U-value helps but is not needed.

Open: these are a library's case files, not the text of the standard; outdoor
convection is still our 1981 correlation; and 0.414 may take the altitude off
twice, since we already use Denver's air density. It is what `Case600.mo` does.
The house model still uses the fixed coefficients, the ones that pass 1995, so
its heating may run high by about a tenth.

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

## Which questions narrow the answer

`cargo run --release -p abrigo-thermal --example questions`: everything a
household might not have said varies at once; the width is the 5th to 95th
percentile of annual heating as a share of the median, averaged over five
cities.

| asked | width |
|---|---|
| nothing | 255 % |
| 1. how much of the home do you heat | 186 % |
| 2. and how warm do you keep it | 138 % |
| 3. and is there insulation above the ceiling | 101 % |

Alone, these change the width by less than a tenth and can go: draughts, how
good walls and roof are, brick or timber, single or double glass, how many
live there, size of the home. The hours of heating are worth little by
themselves (241 %). The kind of house is still needed to know which works
apply.

Limits: the levels of each answer are our assumptions (size 0.7/1/1.4 of the
reference, heated share 0.2/0.6/1, temperature ±2 K, leakage 0.7/1/1.4,
conduction 0.8/1/1.25), and a different spread would reorder close ones. A
person may not know the answer, above all the third. Whether the narrower
range still covers measured homes is **not shown**: the five blind cases have
been seen.

The range the page prints today holds only hours, temperature, draughts and
conduction fixed around the reference house; it is narrower than the first row
because it takes size, heated share and insulation as known.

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

**Puerto Montt: not explainable with public data. Closed.** No single change
closes it. A second, independent survey agrees with the first (INFOR, *Bosques,
Energía, Sociedad* 15, 2022: about 19,500 kWh per wood-burning home in 2019,
against 21,400 in CDT 2019), so the figure is unlikely to be a fluke. Three
explanations, one at a time:

- **Wood bought without records: no.** Both yardsticks are household surveys;
  what a family burns is counted however it was bought. The informality is real
  (INFOR 15, regional: 35 % through untraceable resellers, 18 % gathered) and
  does not enter this comparison.
- **Wet wood: at most in part, and unmeasured.** Bought by volume, the dry wood
  in a cubic metre is the same, and boiling off more water costs about 5 % going
  from 25 % to 60 % moisture, dry basis (19 MJ/kg dry wood, assumed; 2.44 MJ/kg
  of water). A worse fire could cost much more: a stove 25 % less efficient
  takes the ratio from 0.64 to 0.85. We found no measured moisture or efficiency
  for Puerto Montt homes.
- **Hours of use: at most in part, and unmeasured.** Heating 07-23 gives 0.89.
  The survey's consumption equals about nine hours a day at the stove's full
  power for nine months, which points to fires kept burning, but no public
  figure for hours was found (INFOR 15 and the 2024 draft air plan for Los Lagos
  do not give one).

Another lead, not tested: 31 % of the urban wood and pellet appliances in Puerto
Montt are cook stoves (INFOR 15, table of appliances by commune), which also
cook and are less efficient than a heater. Measuring moisture, hours and indoor
temperature in real homes would settle it. Nothing was tuned to match.

Sources: <https://observatoriobes.infor.cl/wp-content/uploads/2023/12/revista-bes-15.pdf>,
<https://consultasciudadanas.mma.gob.cl/storage/act/160/PDA%20Macrozona%20Los%20lagos%2019-04-2024%20webinar_.pdf>
(read 2026-12-29).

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
Shade left up in winter adds heating: 5 to 28 % of July in the brick and timber
houses over the five cities, 3 to 12 % in the semi-detached one. It must come
down. Flats are left out: with windows always shut the model has them hot every
hour.
