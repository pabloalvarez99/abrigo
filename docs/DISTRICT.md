# Where a comuna should start

`cargo run --release -p abrigo-economics --example district` (about 5 minutes).
Homes by walls and heating: counted by this project (`data/census/heating.csv`). Fuente: INE, Censo de Población y Vivienda 2024.
The tables here are computed with those counts and are offered under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
Yield: CLP saved **in July** for every 1,000 CLP spent, across all homes that can
have the work; margins in brackets.

| comuna | ceiling insulation | night curtains | walls | draught sealing | homes left out |
|---|---|---|---|---|---|
| Santiago | 31 (11 to 59) | 29 (4 to 96) | 6 (1 to 13) | **-4** (-12 to -1) | 32 % |
| Concepción | 18 (6 to 38) | 48 (7 to 93) | 8 (0 to 10) | **-3** (-9 to 1) | 21 % |
| Temuco | 18 (6 to 37) | 22 (5 to 57) | 3 (1 to 5) | 0 (-3 to 3) | 13 % |
| Puerto Montt | 17 (6 to 35) | 13 (5 to 29) | 2 (1 to 3) | 1 (0 to 7) | 6 % |
| Coyhaique | 15 (6 to 31) | 6 (3 to 13) | 1 (0 to 2) | 0 (0 to 2) | 5 % |

**What it says.** Ceiling insulation and, where money is very short, closing
curtains at night come first by a wide margin; the margins do not separate
those two. Ceiling insulation also warms a home by 3 to 4 °C at the same spend,
curtains by about 1. **Draught sealing is not worth a programme on these
figures**: the permanent vents that must come with it let out as much heat as it
saves, or more (negative: the home spends more). Floor insulation comes out the
same way. Both are figures for homes that have no vents today.

**Before acting on it.**

- **Every home has to be inspected** for braziers, unflued heaters, water
  heaters, vents and a CO alarm. The life rule does not bend for a programme.
- Homes with an unflued heater (most of the gas and paraffin ones) get no
  insulation or sealing until it is replaced: 12,717 homes in Santiago for the
  ceiling alone, against the 4,817 that can have it today.
- "Left out" homes match no catalog house or have no modelled heater.
- **Flats are the least reliable homes in the model.** The central figure gives
  their windows all the sun; in a dense block much of it is blocked (the costly
  end of the range assumes half, a factor of ours, not measured). Santiago's
  figures lean heavily on concrete flats.
- The Census says nothing of insulation: every home is taken as uninsulated, so
  savings lean high where some are insulated.
- Prices are market estimates; a tender will differ.
- One month, one typical year.
