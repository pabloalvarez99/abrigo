# Wood stoves: efficiency and how many there are of each

Read 29-12-2026.

## Efficiency by type

| type | efficiency | what it is | source |
|---|---|---|---|
| open fireplace | 0.12 | seasonal, in use | CDT/In-Data 2019, p. 281 |
| salamander (cast iron, one chamber) | 0.32 | seasonal, in use | same |
| wood cooker, home-made heater | 0.40 | seasonal, in use | same |
| single chamber (no damper plate) | 0.45 | seasonal, in use | same |
| double chamber (with damper plate) | 0.60 | seasonal, in use | same |
| certified under DS 39 | 0.71 average, 0.58 to 0.87 | laboratory test, **not** seasonal | MMA, draft revision of DS 39, Res. 07923-2024, recital 24 |

The same report disagrees with itself: its projection chapter uses 0.7 for
balanced-draught double chamber, 0.6 for any other wood heater and 0.5 for
salamanders; its certification-label method uses 0.65 for **any** appliance with
a flue. That last figure is what the engine has for wood stoves: it has a
source, but a generic one, not one for wood stoves. The values by type are the
ones measured as use, so they are the ones taken here.

A certified stove is taken as 0.60 to 0.71: the test figure is an upper end.

## How many of each, % of wood appliances in the comuna

| type | Concepción (survey 2015) | Temuco (inventory 2020) | Puerto Montt (report 2021) | Coyhaique (survey 2015) |
|---|---|---|---|---|
| certified | - | 26 | 7.5 | - |
| double chamber | 56.9 | 25.7 | 27.0 | 18.6 |
| single chamber | 13.8 | 9 | 23.6 | 37.2 |
| wood cooker | 11.3 | 15.7 | 33.1 | 38.1 |
| salamander | 13.1 | 1.5 | 0.4 | 6.2 (with home-made) |
| other, fireplace | 4.4 | 1.1 | 0.1 (home-made) | - |
| pellet (not wood) | - | 21 | 8.4 | - |

Pellet is left out of the shares below.

- Concepción: inventory of Concepción Metropolitano, table 11, [CPC Biobío](http://www.cpcbiobio.cl/wp-content/uploads/2016/07/CAPITULO-I_Fuentes-area_Lena.pdf).
- Temuco: DS 8/2023 (Diario Oficial 7-03-2025), recitals, [published text](https://ppda.mma.gob.cl/wp-content/uploads/2025/03/DS-N%C2%B008.2023-Publicacion-DO-en-PDA-actualizado.pdf). Pellet is our reading: certified and pellet add up to 47.1 %.
- Puerto Montt: [final report, Puerto Montt and Puerto Varas](https://planesynormas.mma.gob.cl/archivos/2021/proyectos/Informe_Final_Pto_Montt_Pto_Varas.pdf), table 21. Its table 12 (inventory 2017) gives another split, with 49 % double chamber.
- Coyhaique: MORI 2015 as quoted by [DICTUC 2024](https://airecoyhaique.mma.gob.cl/wp-content/uploads/2025/02/Informe-Estudio-de-revision-del-plan-descontaminacion-atmosferica-DICTUC-2024.pdf), table 3-8. Thousands of stoves have been replaced since, mostly by pellet and paraffin.
- Santiago: wood heats 104 of 206,458 households of the comuna (Census 2024); no split needed.
- "Damper plate" is read as double chamber, as DICTUC does (table 3-11).

## Predicted before running the model

Ratio simulated / surveyed, whole home, with the usual heater. Fuel goes as
1 / efficiency, so this is arithmetic on the ratios of `GAP.md`:
new = old x 0.65 x sum(share / efficiency). Not blind: `GAP.md` already had the
Puerto Montt figures for 0.60, 0.45 and 0.32.

| city | now | with the city's own mix | if all double chamber | if all single chamber | if all salamander |
|---|---|---|---|---|---|
| Santiago (paraffin) | 0.87 | 0.87 | - | - | - |
| Concepción | 1.29 | 1.72 to 1.95 | 1.40 | 1.86 | 2.62 |
| Temuco | 0.90 | 1.13 to 1.18 | 0.98 | 1.30 | 1.83 |
| Puerto Montt | 0.64 | 0.87 to 0.88 | 0.69 | 0.92 | 1.30 |
| Coyhaique | 0.68 | 1.01 | 0.74 | 0.98 | 1.38 |

So the sourced values should bring Puerto Montt and Coyhaique closer, move
Temuco a little past 1 and **make Concepción much worse**. If the run says
otherwise, the run or this arithmetic is wrong.

The survey figure is not a meter: half of it is a model that used these same
efficiencies (`GAP.md`), so agreement would not prove them.

## Run afterwards

With the wood efficiency of each city's mix (harmonic mean: 0.457, 0.507,
0.475, 0.438) and nothing else changed: Concepción 1.84, Temuco 1.16, Puerto
Montt 0.88, Coyhaique 1.01, as predicted.

The engine's own mapping then went in (`set_wood_stove`; «other, fireplace» of
Concepción counted as open fireplace): **Concepción 1.91**, Temuco 1.15, Puerto
Montt 0.88, Coyhaique 1.00, Santiago 0.87. Against the nearer yardstick
Concepción is 1.35, above the band of `tests/real_data.rs`. That is accepted and
recorded there; neither the band nor any other figure was moved to fit. The
cause is unknown.

**None of this was blind.** The predictions are arithmetic on ratios that had
already been run, the Puerto Montt ones had been computed before, and the
efficiencies were known when they were written. What they show is that no value
was picked after seeing the result.

The certified stove's 0.71 is a laboratory figure; at home it usually does
worse, and the page must say so.
