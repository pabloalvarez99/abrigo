#!/usr/bin/env python3
"""Occupied homes by wall material and heating fuel, for the comunas we have weather for.

Run: uv run --no-project --with duckdb scripts/census.py DIR
DIR holds viviendas.parquet and hogares.parquet of the Censo 2024 microdata.
The script stops if the national totals differ from INE's published tables.
"""

import csv
import sys
from pathlib import Path

import duckdb

COMUNAS = {13101: "santiago", 8101: "concepcion", 9101: "temuco", 10101: "puerto-montt", 11101: "coyhaique"}
WALLS = {1: "concrete", 2: "masonry", 3: "stud-lined", 4: "stud-unlined", 5: "earth", 6: "precarious", -99: "undeclared"}
# Census answer -> (label, heater id of the catalog, or "" when it has none).
FUELS = {
    1: ("gas", "lpg"),
    2: ("paraffin", "kerosene"),
    3: ("firewood", "wood"),
    4: ("pellet", "pellet"),
    5: ("charcoal", "brazier"),
    6: ("electricity", "electric"),
    7: ("other", ""),
    8: ("does not heat", ""),
    -99: ("undeclared", ""),
}
# National totals of INE's tables V2.4 (walls, homes) and H1.4 (fuel, households).
WALL_TOTALS = {1: 1499949, 2: 2754185, 3: 1854738, 4: 176313, 5: 106790, 6: 14752, -99: 1445}
FUEL_TOTALS = {1: 1688313, 2: 680755, 3: 1606997, 4: 137853, 5: 13426, 6: 1283687, 7: 24691, 8: 1159827, -99: 978}
# Which catalog house stands for a kind of dwelling and wall. The census does not
# say whether a house is insulated, attached, extended or on two floors. Flats
# have no orientation: the catalog's three differ only in it.
HOUSES = {
    ("house", "masonry"): "brick",
    ("house", "stud-lined"): "timber",
    ("house", "stud-unlined"): "timber",
    ("house", "earth"): "adobe",
    ("flat", "masonry"): "flat",
    ("flat", "concrete"): "concrete-flat",
}


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    data = Path(sys.argv[1])
    homes = f"'{data / 'viviendas.parquet'}'"
    households = f"'{data / 'hogares.parquet'}'"
    query = duckdb.sql
    walls = dict(query(f"select p4a_mat_paredes, count(*) from {homes} where p4a_mat_paredes is not null group by 1").fetchall())
    fuels = dict(query(f"select p14_comb_calefaccion, count(*) from {households} where p14_comb_calefaccion is not null group by 1").fetchall())
    if walls != WALL_TOTALS or fuels != FUEL_TOTALS:
        sys.exit(f"totals differ from INE's tables: {walls} {fuels}")

    rows = query(f"""
        select v.comuna, v.p2_tipo_vivienda, v.p4a_mat_paredes, h.p14_comb_calefaccion, count(*)
        from {households} h join {homes} v using (id_vivienda)
        where v.comuna in ({", ".join(map(str, COMUNAS))})
          and v.p4a_mat_paredes is not null and h.p14_comb_calefaccion is not null
        group by all
    """).fetchall()

    counts: dict[tuple, int] = {}
    for comuna, kind, wall, fuel, n in rows:
        dwelling = {1: "house", 3: "flat"}.get(kind, "other")
        key = (comuna, dwelling, WALLS[wall], fuel)
        counts[key] = counts.get(key, 0) + n

    out = Path(__file__).resolve().parent.parent / "data" / "census" / "heating.csv"
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("w", newline="") as f:
        writer = csv.writer(f, lineterminator="\n")
        writer.writerow(["city", "comuna_code", "dwelling", "wall", "fuel", "house", "heater", "households"])
        for (comuna, dwelling, wall, fuel), n in sorted(counts.items()):
            label, heater = FUELS[fuel]
            writer.writerow([COMUNAS[comuna], comuna, dwelling, wall, label, HOUSES.get((dwelling, wall), ""), heater, n])


if __name__ == "__main__":
    main()
