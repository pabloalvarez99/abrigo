"""Writes crates/solar/tests/pvlib_reference.csv, the outside opinion for abrigo-solar.

Sun position: pvlib's implementation of NREL SPA (geometric elevation).
Tilted irradiance: pvlib's Perez 1990, all-sites composite coefficients.
Usage: pip install pvlib==0.16.2 && python scripts/solar_reference.py
"""
import random
from pathlib import Path

import pandas as pd
import pvlib

SITES = [(-18.48, -70.31), (-36.827, -73.050), (-45.571, -72.068), (-53.16, -70.91), (40.0, -105.25)]
rng = random.Random(1990)
rows = ["lat,lon,year,month,day,hour,altitude_deg,azimuth_deg,ghi,dni,dhi,tilt_deg,surface_azimuth_deg,sky_diffuse"]
while len(rows) <= 400:
    lat, lon = rng.choice(SITES)
    t = pd.Timestamp("2015-01-01", tz="UTC") + pd.Timedelta(minutes=rng.randrange(20 * 525_960))
    pos = pvlib.solarposition.get_solarposition(pd.DatetimeIndex([t]), lat, lon)
    zenith, azimuth, altitude = (float(pos[c].iloc[0]) for c in ("zenith", "azimuth", "elevation"))
    day = altitude > 3
    # Keep some nights for the sun position, mostly days for the sky model.
    if not day and rng.random() < 0.9:
        continue
    # Bounded by the sun's height, so every sampled sky is one that can happen.
    up = max(0.0, pvlib.tools.sind(altitude))
    dni = rng.uniform(0, 1000) * min(1.0, 3 * up) if day else 0.0
    dhi = rng.uniform(5, 40 + 400 * up) if day else 0.0
    ghi = dhi + dni * max(0.0, pvlib.tools.cosd(zenith))
    tilt = rng.choice([0, 20, 35, 60, 90, 90, 90])
    facing = rng.choice([0, 45, 90, 180, 270, 315])
    sky = ""
    if day:
        airmass = pvlib.atmosphere.get_relative_airmass(zenith, "kastenyoung1989")
        value = pvlib.irradiance.perez(tilt, facing, dhi, dni, pvlib.irradiance.get_extra_radiation(t.day_of_year),
                                       zenith, azimuth, airmass, model="allsitescomposite1990")
        sky = f"{float(value):.3f}"
    rows.append(f"{lat},{lon},{t.year},{t.month},{t.day},{t.hour + t.minute / 60:.6f},{altitude:.4f},{azimuth:.4f},"
                f"{ghi:.2f},{dni:.2f},{dhi:.2f},{tilt},{facing},{sky}")
out = Path(__file__).parent.parent / "crates/solar/tests/pvlib_reference.csv"
out.write_text("\n".join(rows) + "\n")
