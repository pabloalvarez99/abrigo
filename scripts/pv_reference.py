"""Writes crates/solar/tests/pvlib_pv.csv: pvlib's Faiman and PVWatts answers.

Usage: pip install pvlib==0.16.2 && python scripts/pv_reference.py
"""
import random
from pathlib import Path

import pvlib

rng = random.Random(2008)
rows = ["poa,air_c,wind,rated,cell_c,ac"]
for _ in range(300):
    poa, air, wind, rated = rng.uniform(0, 1200), rng.uniform(-15, 35), rng.uniform(0, 12), rng.uniform(500, 8000)
    cell = float(pvlib.temperature.faiman(poa, air, wind))
    dc = float(pvlib.pvsystem.pvwatts_dc(poa, cell, rated, -0.0035)) * (1 - 0.1408)
    ac = float(pvlib.inverter.pvwatts(dc, rated / 1.2 / 0.96))
    rows.append(f"{poa:.4f},{air:.4f},{wind:.4f},{rated:.4f},{cell:.6f},{ac:.6f}")
out = Path(__file__).parent.parent / "crates/solar/tests/pvlib_pv.csv"
out.write_text("\n".join(rows) + "\n")
