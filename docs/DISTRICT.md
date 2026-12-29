# Where a comuna should start

`cargo run --release -p abrigo-economics --example district` (about 5 minutes).
Homes by walls and heating: INE, Census 2024 (`data/census/heating.csv`).
Yield: CLP saved **in July** for every 1,000 CLP spent, across all homes that can
have the work; margins in brackets.

| comuna | ceiling insulation | night curtains | next best | homes left out |
|---|---|---|---|---|
| Santiago | 35 (12-67) | 30 (6-80) | double glazing 5 (1-9) | 87 % |
| Concepción | 20 (7-43) | 26 (7-55) | draught sealing 3 (1-14) | 53 % |
| Temuco | 20 (7-42) | 17 (6-35) | draught sealing 3 (1-13) | 28 % |
| Puerto Montt | 19 (7-40) | 13 (5-27) | draught sealing 4 (1-16) | 12 % |
| Coyhaique | 17 (7-36) | 7 (3-13) | draught sealing 2 (1-7) | 6 % |

**What it says.** Ceiling insulation and, where money is very short, closing
curtains at night come first by a wide margin; between those two the margins do
not separate them (except Coyhaique's central figures). Ceiling insulation also
warms a home by 3 to 5 °C at the same spend, curtains by about 1. Walls and
double glazing warm, but cost many times more per peso saved.

**Before acting on it.**

- **Every home has to be inspected** for braziers, unflued heaters, water
  heaters, vents and a CO alarm. The life rule does not bend for a programme.
- Homes with an unflued heater (most of the gas and paraffin ones) get no
  insulation or sealing until it is replaced: 22,733 homes in Santiago for the
  ceiling alone, more than the 4,817 that can have it today.
- "Left out" homes match no catalog house (mostly concrete flats in Santiago) or
  have no modelled heater. Santiago's ranking speaks for a small part of the
  comuna.
- The Census says nothing of insulation: every home is taken as uninsulated, so
  savings lean high where some are insulated.
- Prices are market estimates; a tender will differ.
- One month, one typical year; flats are the least reliable homes in the model.
