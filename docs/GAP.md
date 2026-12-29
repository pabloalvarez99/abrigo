# Why the whole-home simulation gives 0.87 of the survey in Santiago and 0.64 in Puerto Montt

## Expected, written before the run (29-12-2026)

Not blind for four of the five: `examples/gap.rs` had already been run with rooms,
hours, thermostat and a stove 25 % worse (see `VALIDATION.md`). What is new here
is the stove efficiencies the survey itself uses, and wood moisture.

| one cause | expected Santiago | expected Puerto Montt | would explain it if |
|---|---|---|---|
| rooms heated (all / 20 %) | moves a lot (1.26 / 0.47) | hardly upward (0.66 / 0.20) | the true share is known and closes the gap |
| hours (5 h / 07-23) | 0.6-1.25 | 0.5-0.9 | households heat longer than assumed |
| thermostat (16 / 21 °C) | 0.4-1.3 | 0.35-0.85 | homes are kept warmer than 19 °C |
| wet wood (heat of the extra water only) | none (paraffin) | 0.67-0.75 | |
| stove efficiency as the survey's: 0.60, 0.45, 0.32 | none (unflued, 1.0) | 0.69, 0.92, 1.30 | the usual stove is single chamber |

The stove row is arithmetic (fuel goes as 1 / efficiency), so it is the one with
the most to say; which stoves Puerto Montt homes own decides it.

## Result

`cargo run --release -p abrigo-thermal --example gap`. Simulated / surveyed,
whole home; one change at a time. Nothing in the engine was changed.

| one cause | Santiago | Puerto Montt |
|---|---|---|
| as assumed | 0.87 | 0.64 |
| rooms: all / 20 % of floor | 1.26 / 0.47 | 0.66 / 0.20 |
| hours: 5 h / 07-23 | 0.59 / 1.25 | 0.48 / 0.89 |
| thermostat: 16 / 21 °C | 0.41 / 1.27 | 0.36 / 0.85 |
| wet wood, 35 % / 50 % instead of 20 % (x 1.04 / 1.11) | - | 0.67 / 0.71 |
| wood stove 0.60 / 0.45 / 0.32 | - | 0.69 / 0.93 / 1.30 |

The stove and rooms rows came out as expected.

**Puerto Montt.** The one change that nearly closes it is the efficiency of the
stove: we assume 0.65, the survey itself uses 0.60 for two-chamber stoves, 0.45
for one chamber and 0.32 for a salamandra. With one chamber the ratio is 0.93.
We have not found how many homes of the zone own each, so this is **the likeliest
cause, not a shown one**. Our 0.65 is an assumption with no source.

**Santiago.** No single cause can be chosen: hours, temperature and rooms each
cross 1 within plausible values, and none has a measurement behind it (the survey
asks how warm the home feels, not degrees; we found no hours by zone).

**The yardstick is not a meter** (CDT 2019, pp. 276-281). Its heating figure is
half an estimate from appliances (quantity of fuel, or for unthermostatted ones
also hours x a nominal power) and half a degree-day model of the home with an
empirical factor by zone (1.53 where Puerto Montt is, 0.78 where Santiago is) and
those same stove efficiencies, then adjusted to bills and to the national energy
balance. A gap of 10-35 % against it does not by itself say which side is wrong.
A second survey (INFOR 15, 2022) gives about 19,500 kWh per wood-burning home
in 2019, so a high consumption is not only CDT's.

## Stove efficiency: what each city will give, written before computing (29-12-2026)

Our 0.65 has no source and will be replaced. The only official values in hand
are those CDT 2019 (p. 280) uses as real seasonal efficiencies. The engine burns
heat / efficiency, so each city should give today's ratio x 0.65 / efficiency
(whole home). Santiago's usual heater is paraffin and does not move. **Puerto
Montt had already been computed above; Concepción, Temuco and Coyhaique had
not.** The choice of value must not come from this table.

| city | today (0.65) | two chambers 0.60 | one chamber 0.45 | cooker or home-made 0.40 | salamandra 0.32 |
|---|---|---|---|---|---|
| Santiago | 0.87 | 0.87 | 0.87 | 0.87 | 0.87 |
| Concepción | 1.29 | 1.40 | 1.86 | 2.10 | 2.62 |
| Temuco | 0.90 | 0.98 | 1.30 | 1.46 | 1.83 |
| Puerto Montt | 0.64 | 0.69 | 0.92 | 1.04 | 1.30 |
| Coyhaique | 0.68 | 0.74 | 0.98 | 1.11 | 1.38 |

So one low value for everyone would close Puerto Montt and Coyhaique and push
Concepción to nearly twice the survey. Only a count of stoves by type in each
city can say which mix applies.

Run afterwards with each city's mix of stoves (`STOVES.md`, by `datos`):
Concepción 1.84, Temuco 1.16, Puerto Montt 0.88, Coyhaique 1.01. The arithmetic
held; what it means for Concepción is open.
