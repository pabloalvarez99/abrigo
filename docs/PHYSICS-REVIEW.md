# Thermal engine review

29 December 2026. The legacy run is from `main` at `2e8c8b3`. The revised
fixture was reviewed at `motor` commit `d03c55b`, which includes `52855e0`.

## Two coupled thermostats

Run `cargo test -p abrigo-thermal --test multizone_thermostat`.
The two tests use one hourly step, two identical rooms at 15 °C, outdoors
at 15 °C, and one adiabatic massless surface per room. Storage and infiltration
each give 20.1 W/K per room, and mixing gives 40.2 W/K. In temperature rises
`x` above 15 °C, the power in room `i` is `40.2 (2 x_i - x_j)` W.

- With heat-only setpoints of 20 and 16 °C and 500 W per room available, the
  first room needs 301.5 W. The second reaches 17.5 °C from mixing alone.
  The solver instead gives 20 and 16 °C, 361.8 W of heat, and 120.6 W of
  cooling in a room with no cooling equipment.
- At setpoints of 20 and 18 °C with a 100 W limit in both rooms, the initial
  unlimited solve asks for 281.4 W and 40.2 W. Capping the first room makes the
  second hit its limit too. The exact result is 200 W total and about
  17.488 °C in each room. The solver gives 17.744 and 18.000 °C with 230.9 W
  total. The second room's heater exceeds its limit by 30.9 W.

The correction needs to recheck both power direction and capacity after the
coupled solve. It also needs to allow previously idle equipment to activate
if another zone moves the temperature outside its deadband. The residential
assessment currently sets a thermostat in only one zone. Cases 600 and 900
also have one zone, so their results do not exercise either failure.

## BESTEST 1995 comparison

All 14 results from the legacy run lie within the ranges in Part III of the
[original NREL report][legacy], printed pages 3-2 to 3-5. I used the published
range columns for the loads and the extrema of the eight published programs
for the free-float temperatures.

## Revised BESTEST comparison

Run `./scripts/fetch-bestest.sh` then
`cargo test -p abrigo-thermal --test bestest -- --nocapture` on `d03c55b`.
The table uses the `all` output. I checked the 14 bounds independently against
Tables B8-1 to B8-5 in the [published Annex B8 comparison tables][b8].

| Output | 600 / 600FF | Example min–max | 900 / 900FF | Example min–max |
|---|---:|---:|---:|---:|
| Annual heating, MWh | 4.259 | 3.993–4.504 | 1.639 | 1.379–1.814 |
| Annual sensible cooling, MWh | 5.856 | 5.432–6.162 | 2.370 | 2.267–2.714 |
| Hourly peak heating, kW | 3.059 | 3.020–3.359 | 2.618 | 2.443–2.778 |
| Hourly peak sensible cooling, kW | 6.290 | 5.422–6.481 | 3.041 | 2.556–3.376 |
| Free-float hourly minimum, °C | −11.993 | −13.8 to −9.9 | 1.428 | 0.6–2.2 |
| Free-float hourly maximum, °C | 65.806 | 62.4–68.4 | 44.553 | 43.3–46.0 |
| Free-float annual mean, °C | 25.038 | 24.3–26.1 | 25.043 | 24.5–25.7 |

All 14 lie inside the example-program ranges. The four annual loads also
lie inside the base-case rows of normative Annex A3, Tables A3-1 and A3-4,
as updated in [ASHRAE 140-2023 Addendum c][a3]. These checks cover only
the outputs listed here and the repository's approximate fixture.

The [NREL update report][spec], §§5.2.1.5–5.2.1.6 and Annex B3.1, identifies
two differences in the revised fixture:

- The 0.414 ACH correction applies when using standard-density air. Abrigo
  already lowers air density with elevation, so the revised fixture applies
  a second reduction. The existing `but-air` run restores 0.5 ACH and gives
  1.823 MWh for Case 900 heating, 0.009 MWh above the example maximum.
  The other 13 remain inside their example ranges.
- The revised raised floor uses outside air temperature underneath, with
  zero underside wind and no incident solar radiation. The fixture still
  uses a fixed 10 °C boundary.

## Regression gates

`revised_weather_against_the_newer_ranges` runs Denver weather with legacy
inputs. The old assertion required exactly four misses and failed if any of
them improved into range. On `sol`, run the diagnostic with
`cargo test -p abrigo-thermal --test bestest revised -- --ignored --nocapture`.
Use the revised-case range check on `motor` to detect regressions against its
documented configuration, alongside the independent 1995 minimum–maximum
checks. A passing benchmark needs an input set that matches the claim.

[legacy]: https://pubs.iea-stshc.org/Data/Sites/1/publications/6231.pdf#page=250
[b8]: https://www.trane.com/content/dam/Trane/Commercial/software/trace-3d-plus/TRACE3DPlus_V6_2_ASHRAESTD140_Results.pdf
[a3]: https://www.ashrae.org/File%20Library/Technical%20Resources/Standards%20and%20Guidelines/Standards%20Addenda/140_2023_c_20261030.pdf
[spec]: https://publications.anl.gov/anlpubs/2020/05/158451.pdf
